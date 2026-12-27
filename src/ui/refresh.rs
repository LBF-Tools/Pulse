use super::*;

// Compare the same rounded numbers used by the renderer. Formatting all
// numeric labels twice per visible row used to allocate even on a quiet tick.
#[derive(PartialEq)]
pub(super) struct VisibleRow {
    key: Option<Key>,
    group: bool,
    alerts: u16,
    name: String,
    values: [(Option<u64>, i32); columns::COUNT - 2],
}
const ALL: u16 = (1 << columns::COUNT) - 1;
impl VisibleRow {
    fn changed(&self, next: &Self) -> u16 {
        // Group membership changes the font and background. Within a
        // stripe, values may match even after a reorder.
        if self.group != next.group {
            return ALL;
        }
        let mut mask = u16::from(self.key != next.key || self.name != next.name);
        mask |= self.alerts ^ next.alerts;
        if !self.group && self.key.map(|k| k.pid) != next.key.map(|k| k.pid) {
            mask |= 1 << 1;
        }
        for (i, (a, b)) in self.values.iter().zip(&next.values).enumerate() {
            if a != b {
                mask |= 1 << (i + 2);
            }
        }
        mask
    }
}
impl App {
    pub(super) fn alert_cells(&self, row: &crate::model::Row, group: bool) -> u16 {
        let limits = self.view.limits;
        if group || !limits.enabled() {
            return 0;
        }
        (u16::from(limits.cpu_hit(row) && self.live_columns.contains(2)) << 2)
            | (u16::from(limits.memory_hit(row) && self.live_columns.contains(3)) << 3)
    }
    pub(super) fn heat(&self, row: &crate::model::Row, col: usize) -> i32 {
        let fraction = match col {
            2 => row.cpu.unwrap_or_default() / 100.,
            3 => self
                .view
                .snap
                .as_ref()
                .and_then(|s| s.ram)
                .map_or(0., |(_, total)| {
                    row.memory.unwrap_or(0) as f64 / total.max(1) as f64
                }),
            5 => row.peak.unwrap_or_default() / 100.,
            _ => return 0,
        };
        if fraction < 0.001 {
            return 0;
        }
        // Keep small, meaningful readings visible without repainting for
        // changes that round to the same tint and displayed number.
        3 + (fraction.min(1.).sqrt() * 32.).round() as i32
    }
    // Windows repaints the cell bounds on a selection change. With a
    // short list, the colored stripe also spans the unused scrollbar space.
    // Cover the old and new rows for mouse, keyboard and automatic moves.
    pub(super) unsafe fn refresh_selection(&mut self, pos: Option<usize>) {
        let old = std::mem::replace(&mut self.highlighted, pos);
        if old == pos || self.theme.contrast {
            return;
        }
        for i in old.into_iter().chain(pos) {
            let mut bounds = RECT::default();
            if send(self.list, LVM_GETITEMRECT, i, ptr(&mut bounds)) != 0 {
                self.invalidate_stripe(bounds);
            }
        }
    }
    unsafe fn invalidate_stripe(&self, mut bounds: RECT) {
        bounds.left = 0;
        bounds.right = self.width;
        InvalidateRect(self.list, &bounds, 0);
    }
    pub(super) fn visible_row(&self, i: usize) -> Option<VisibleRow> {
        let row = self.view.display(i)?;
        let mut values = [(None, 0); columns::COUNT - 2];
        for col in self.live_columns.iter().filter(|&id| id >= 2) {
            let value = match col {
                RAM_CHANGE | PRIVATE_CHANGE => self.view.memory_change(i, col).paint_key(),
                _ => row.display_value(col),
            };
            values[col - 2] = (value, self.heat(row, col));
        }
        let group = self.view.row(i).is_none();
        Some(VisibleRow {
            key: self.view.icon_key(i),
            group,
            alerts: self.alert_cells(row, group),
            name: self.view.label(i, 0),
            values,
        })
    }
    pub(super) unsafe fn refresh_row(&self, i: usize, old: Option<VisibleRow>) {
        let mask = match (old, self.visible_row(i)) {
            (Some(a), Some(b)) => a.changed(&b),
            _ => ALL,
        };
        if mask == 0 {
            return;
        }
        let mut bounds = RECT::default();
        if self.theme.contrast || send(self.list, LVM_GETITEMRECT, i, ptr(&mut bounds)) == 0 {
            send(self.list, LVM_REDRAWITEMS, i, i as isize);
            return;
        }
        if mask == ALL {
            self.invalidate_stripe(bounds);
            return;
        }
        // Coalesce only physically adjacent columns. The header allows
        // users to drag columns into a different order.
        let mut pending = false;
        for (col, b) in self.columns.iter().enumerate() {
            if mask & (1 << col) == 0 || b.right <= b.left {
                continue;
            }
            if pending && bounds.right != b.left {
                InvalidateRect(self.list, &bounds, 0);
                pending = false;
            }
            if !pending {
                bounds.left = b.left;
            }
            bounds.right = b.right;
            pending = true;
        }
        if pending {
            InvalidateRect(self.list, &bounds, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repaint_follows_visible_values_and_process_identity() {
        let mut row = VisibleRow {
            key: Some(Key { pid: 42, born: 1 }),
            group: false,
            alerts: 0,
            name: "test".into(),
            values: Default::default(),
        };
        let mut next = VisibleRow {
            key: row.key,
            group: false,
            alerts: 0,
            name: row.name.clone(),
            values: Default::default(),
        };
        assert_eq!(row.changed(&next), 0);
        // A threshold can be crossed without changing a rounded label.
        next.alerts = 1 << 2;
        assert_eq!(row.changed(&next), 1 << 2);
        next.alerts = 0;
        next.values[0].0 = Some(20);
        next.values[1].1 = 3;
        assert_eq!(row.changed(&next), 0b1100);
        row.key.as_mut().unwrap().born += 1;
        assert_eq!(row.changed(&next), 0b1101);
        next.key.as_mut().unwrap().pid += 1;
        assert_eq!(row.changed(&next), 0b1111);
        next.values = row.values;
        assert_eq!(row.changed(&next), 0b11);
        next.group = true;
        assert_eq!(row.changed(&next), ALL);
    }
}
