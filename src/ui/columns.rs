use super::*;

pub(super) const COUNT: usize = 15;
pub(super) const HEADINGS: [&str; COUNT] = [
    "Process name",
    "PID",
    "CPU",
    "Working set",
    "Threads",
    "Peak CPU (60 s)",
    "Read I/O",
    "Write I/O",
    "Handles",
    "Private commit",
    "CPU time",
    "Started",
    "Age",
    "RAM Δ",
    "Private Δ",
];
const WIDTHS: [i32; COUNT] = [
    0, 78, 84, 134, 90, 139, 120, 120, 100, 147, 122, 175, 103, 116, 121,
];
const EXIT_WIDTHS: [i32; 6] = [0, 78, 102, 134, 96, 115];

pub(super) const CHOOSE: usize = 53;
pub(super) const IO: usize = 54;
pub(super) const RESET: usize = 55;
pub(super) const NEWEST: usize = 56;
pub(super) const MEMORY: usize = 57;
pub(super) const REBASE: usize = 58;
const MEMORY_MASK: u16 = 0b1011 | 1 << 9 | 1 << RAM_CHANGE | 1 << PRIVATE_CHANGE;
const NEWEST_MASK: u16 = 0b1111 | 1 << 11 | 1 << 12;
pub(super) const FIRST: usize = 130;
pub(super) const LAST: usize = FIRST + COUNT - 1;
pub(super) const CHOICES: [&str; COUNT] = [
    "Process name",
    "&PID",
    "&CPU",
    "W&orking set",
    "&Threads",
    "Pea&k CPU (60 s)",
    "&Read I/O",
    "&Write I/O",
    "&Handles",
    "Pri&vate commit",
    "CP&U time",
    "&Started",
    "&Age",
    "Working set change",
    "Private commit change",
];

// The native list indexes subitems by insertion order even when their
// headers have been dragged. Keep these slots separate from metric IDs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Columns {
    ids: [u8; COUNT],
    count: u8,
}
impl Default for Columns {
    fn default() -> Self {
        Self::from_mask(0b11_1111)
    }
}
impl Columns {
    pub fn from_mask(mask: u16) -> Self {
        let mut cols = Self {
            ids: [0; COUNT],
            count: 0,
        };
        for id in 0..COUNT {
            if id == 0 || mask & (1 << id) != 0 {
                cols.ids[cols.count as usize] = id as u8;
                cols.count += 1;
            }
        }
        cols
    }
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.ids[..self.count as usize]
            .iter()
            .map(|&id| id as usize)
    }
    pub fn id(&self, slot: usize) -> Option<usize> {
        (slot < self.count as usize).then(|| self.ids[slot] as usize)
    }
    pub fn contains(&self, id: usize) -> bool {
        self.iter().any(|c| c == id)
    }
    pub fn comparing(&self) -> bool {
        self.contains(RAM_CHANGE) || self.contains(PRIVATE_CHANGE)
    }
    pub fn io(&self) -> bool {
        self.contains(6) || self.contains(7)
    }
    pub fn change(self, cmd: usize) -> Self {
        match cmd {
            IO => Self::from_mask(0b1100_1111),
            NEWEST => Self::from_mask(NEWEST_MASK),
            MEMORY => Self::from_mask(MEMORY_MASK),
            RESET => Self::default(),
            FIRST..=LAST => {
                let mask = self.iter().fold(0u16, |mask, id| mask | (1 << id));
                Self::from_mask(mask ^ (1 << (cmd - FIRST)))
            }
            _ => self,
        }
    }
    fn order(&self, previous: &[usize]) -> Vec<i32> {
        let mut slots = Vec::with_capacity(self.count as usize);
        for id in previous.iter().copied().chain(self.iter()) {
            if let Some(slot) = self.iter().position(|c| c == id) {
                if !slots.contains(&(slot as i32)) {
                    slots.push(slot as i32);
                }
            }
        }
        slots
    }
}

impl App {
    pub(super) fn live_table(&self) -> bool {
        self.watch.is_none() && self.panel.is_none() && self.review.is_none()
    }
    pub(super) fn table_columns(&self) -> Columns {
        if self.review.is_some() {
            Columns::default()
        } else {
            self.live_columns
        }
    }
    pub(super) unsafe fn column_order(&self) -> Vec<usize> {
        let columns = self.table_columns();
        let mut order = vec![0i32; columns.count as usize];
        if send(
            self.list,
            LVM_GETCOLUMNORDERARRAY,
            order.len(),
            order.as_mut_ptr() as isize,
        ) == 0
        {
            return Vec::new();
        }
        order
            .into_iter()
            .filter_map(|i| columns.id(i as usize))
            .collect()
    }
    pub(super) unsafe fn install_columns(&mut self, order: &[usize]) {
        let cols = self.table_columns();
        self.columns.fill(RECT::default());
        let installed = send(self.header(), HDM_GETITEMCOUNT, 0, 0).max(0) as usize;
        for i in (cols.count as usize..installed).rev() {
            send(self.list, LVM_DELETECOLUMN, i, 0);
        }
        for (i, id) in cols.iter().enumerate() {
            let mut title = wide(if self.review.is_some() {
                exits::HEADERS[id]
            } else {
                HEADINGS[id]
            });
            let mut column = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_FMT | LVCF_SUBITEM,
                fmt: if i == 0 { LVCFMT_LEFT } else { LVCFMT_RIGHT },
                iSubItem: i as i32,
                pszText: title.as_mut_ptr(),
                ..Default::default()
            };
            send(
                self.list,
                if i < installed {
                    LVM_SETCOLUMNW
                } else {
                    LVM_INSERTCOLUMNW
                },
                i,
                ptr(&mut column),
            );
        }
        let slots = cols.order(order);
        send(
            self.list,
            LVM_SETCOLUMNORDERARRAY,
            slots.len(),
            slots.as_ptr() as isize,
        );
        self.arrow();
        self.layout();
    }
    pub(super) unsafe fn column_widths(&self) -> [i32; COUNT] {
        let cols = self.table_columns();
        let compact = self.page_width() < self.px(734);
        let newest = compact && cols == Columns::from_mask(NEWEST_MASK);
        let memory = compact && cols == Columns::from_mask(MEMORY_MASK);
        let width = |id: usize| {
            self.px(if self.review.is_some() {
                if compact {
                    [0, 70, 100, 124, 91, 104][id]
                } else {
                    EXIT_WIDTHS[id]
                }
            } else if memory {
                match id {
                    1 => 64,
                    3 => 108,
                    9 => 120,
                    RAM_CHANGE => 96,
                    PRIVATE_CHANGE => 104,
                    _ => 0,
                }
            } else if newest {
                match id {
                    1 => 65,
                    2 => 68,
                    3 => 110,
                    11 => 164,
                    12 => 88,
                    _ => 0,
                }
            } else if compact && id <= 5 {
                [0, 70, 76, 124, 84, 133][id]
            } else {
                WIDTHS[id]
            })
        };
        let other = cols.iter().map(width).sum::<i32>();
        let usable = self.width
            - self.nav_width()
            - self.px(32)
            - GetSystemMetricsForDpi(SM_CXVSCROLL, self.dpi as u32)
            - 2;
        let mut widths = [0; COUNT];
        for id in cols.iter() {
            widths[id] = if id == 0 {
                (usable - other).max(self.px(150))
            } else {
                width(id)
            };
        }
        widths
    }
    pub(super) unsafe fn size_columns(&self) {
        let widths = self.column_widths();
        for (i, id) in self.table_columns().iter().enumerate() {
            let cx = widths[id];
            if send(self.list, LVM_GETCOLUMNWIDTH, i, 0) != cx as isize {
                send(self.list, LVM_SETCOLUMNWIDTH, i, cx as isize);
            }
        }
    }
    pub(super) unsafe fn change_columns(&mut self, cmd: usize) {
        if !self.live_table() {
            return;
        }
        let old = self.live_columns;
        let next = old.change(cmd);
        if cmd == REBASE && !old.comparing() {
            return;
        }
        let capture = next.comparing() && (!old.comparing() || cmd == REBASE);
        if capture {
            if self.stale() {
                self.note("Wait for a fresh sample to set a memory baseline.");
                return;
            }
            self.view.reset_baseline();
        } else if !next.comparing() && old.comparing() {
            self.view.stop_comparing();
        }
        let order = if cmd == MEMORY {
            vec![0, 1, 3, RAM_CHANGE, 9, PRIVATE_CHANGE]
        } else if matches!(cmd, RESET | IO | NEWEST) {
            Vec::new()
        } else {
            self.column_order()
        };
        let sort_hidden = !next.contains(self.view.sort);
        let preset_sort = matches!(cmd, NEWEST | MEMORY);
        if preset_sort {
            self.view.sort = if cmd == MEMORY { PRIVATE_CHANGE } else { 11 };
            self.view.desc = true;
            self.view.set_frozen(false);
        } else if sort_hidden {
            self.view.sort = 0;
            self.view.desc = false;
            self.view.set_frozen(false);
        }
        self.live_columns = next;
        if old.io() != next.io() {
            let _ = self.workers.control.send(Control::Io(next.io()));
            if next.io() && !self.manual_table() {
                let _ = self.workers.control.send(Control::Refresh);
            }
        }
        self.install_columns(&order);
        // Removing the last comparison column also removes the data behind
        // change filters, even when the sort column is still visible.
        if sort_hidden || preset_sort || capture || (old.comparing() && !next.comparing()) {
            self.rebuild(Update::Sort);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_keep_name_and_reconcile_native_order() {
        let default = Columns::default();
        let memory = default.change(MEMORY);
        assert!(memory.comparing());
        assert_eq!(
            memory.iter().collect::<Vec<_>>(),
            [0, 1, 3, 9, RAM_CHANGE, PRIVATE_CHANGE]
        );
        let single = memory.change(FIRST + RAM_CHANGE);
        assert!(single.comparing());
        assert!(!single.change(FIRST + PRIVATE_CHANGE).comparing());
        assert!(!memory.change(RESET).comparing());
        let newest = default.change(NEWEST);
        assert_eq!(newest.iter().collect::<Vec<_>>(), [0, 1, 2, 3, 11, 12]);
        assert!(!newest.io());
        assert_eq!(newest.change(RESET), default);
        let io = default.change(IO);
        assert_eq!(io.iter().collect::<Vec<_>>(), [0, 1, 2, 3, 6, 7]);
        assert_eq!(io.change(RESET), default);
        assert_eq!(default.change(FIRST), default);
        assert_eq!(
            io.change(FIRST + 1).order(&[0, 7, 1, 3, 2, 6]),
            [0, 4, 2, 1, 3]
        );
        assert!(!io.change(FIRST + 6).change(FIRST + 7).io());
    }
}
