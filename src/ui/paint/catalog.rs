use super::*;
use crate::{catalog::Source, ui::catalog::Catalog};

impl Canvas<'_> {
    pub(super) unsafe fn catalog_view(&self, c: &Catalog) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let services = c.services();
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align);
        };
        let status = if c.pending.is_some() && (c.manual || c.last.is_none()) {
            "Refreshing…"
        } else if c.data.issue.is_some() {
            "Incomplete"
        } else if !services {
            "Classic startup entries"
        } else if c.hold {
            "Paused"
        } else {
            "Live   ·   5 s"
        };
        text(
            status,
            p(145),
            w - p(77),
            p(9),
            p(39),
            2,
            if c.data.issue.is_some() {
                t.amber
            } else {
                t.teal
            },
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        text(
            if services { "Services" } else { "Startup apps" },
            p(19),
            p(186),
            p(52),
            p(100),
            1,
            t.text,
            DT_LEFT,
        );
        let search = a.search_box();
        rounded(
            dc,
            search,
            p(12),
            t.panel,
            if GetFocus() == a.edit { t.teal } else { t.edge },
        );
        text(
            "Refresh   F5",
            w - p(238),
            w - p(139),
            p(55),
            p(99),
            2,
            t.teal,
            DT_CENTER,
        );
        rounded(
            dc,
            rect(w - p(137), p(61), w - p(18), p(93)),
            p(12),
            t.panel,
            t.edge,
        );
        text(
            if !services {
                "Settings  ↗"
            } else if c.hold {
                "Resume"
            } else {
                "Pause"
            },
            w - p(137),
            w - p(18),
            p(61),
            p(93),
            2,
            t.text,
            DT_CENTER,
        );

        let tabs = c.tabs();
        let step = |i: usize| p(18) + (w - p(36)) * i as i32 / tabs.len() as i32;
        rounded(
            dc,
            rect(p(18), p(107), w - p(18), p(147)),
            p(13),
            t.panel,
            t.line,
        );
        for (i, label) in tabs.iter().enumerate() {
            let (l, r) = (step(i), step(i + 1));
            let active = i == c.tab;
            if active {
                let base = if t.contrast {
                    t.selected
                } else {
                    mix(t.panel, t.teal, 16)
                };
                rounded(
                    dc,
                    rect(l + p(3), p(110), r - p(3), p(144)),
                    p(10),
                    base,
                    base,
                );
            }
            text(
                &format!("{label}    {}", c.counts[i]),
                l,
                r,
                p(107),
                p(147),
                2,
                if active && t.contrast {
                    t.on_accent
                } else if active {
                    t.teal
                } else {
                    t.muted
                },
                DT_CENTER,
            );
        }
        let page = a.catalog_page();
        let total = c.visible.len();
        let start = c.selected / page * page;
        let end = (start + page).min(total);
        let mid = if services { w * 43 / 100 } else { w / 2 };
        let split = if services { w - p(244) } else { w - p(196) };
        let bounds = [
            (p(31), mid - p(12)),
            (mid, split - p(10)),
            (split, w - p(159)),
            (w - p(144), w - p(30)),
        ];
        let labels = if services {
            ["Display name", "Service name", "PID", "Status"]
        } else {
            ["Startup item", "Source", "", "Scope"]
        };
        for (i, title) in labels.iter().enumerate() {
            let (l, r) = bounds[i];
            text(
                title,
                l,
                r,
                p(149),
                p(181),
                2,
                t.muted,
                if i >= 2 { DT_RIGHT } else { DT_LEFT },
            );
        }
        self.fill(p(18), p(180), w - p(36), 1, t.line);
        if total == 0 {
            let message = if c.last.is_none() && c.pending.is_some() {
                "Reading Windows entries…"
            } else if c.data.rows.is_empty() && c.data.issue.is_some() {
                "Inventory unavailable"
            } else if !c.query.is_empty() {
                "No matches for this search"
            } else if c.tab != 0 {
                "No entries in this filter"
            } else if services {
                "No services reported"
            } else {
                "No classic startup entries found"
            };
            let y = (p(181) + h - p(135)) / 2;
            text(
                message,
                p(23),
                w - p(23),
                y - p(24),
                y + p(24),
                3,
                t.muted,
                DT_CENTER,
            );
        }
        for (offset, &index) in c.visible[start..end].iter().enumerate() {
            let row = &c.data.rows[index];
            let y = p(181) + offset as i32 * p(34);
            let selected = start + offset == c.selected;
            if selected || offset % 2 == 0 {
                self.fill(
                    p(18),
                    y,
                    w - p(36),
                    p(34),
                    if selected {
                        if t.contrast {
                            t.selected
                        } else {
                            mix(t.panel, t.teal, 18)
                        }
                    } else {
                        t.panel
                    },
                );
            }
            if selected {
                self.fill(p(18), y, p(3), p(34), t.selection_ink(true, t.teal));
            }
            let pid = if row.pid > 0 {
                row.pid.to_string()
            } else {
                "—".to_owned()
            };
            let fields = if services {
                [row.name.as_str(), row.detail.as_str(), &pid, row.label()]
            } else {
                [row.name.as_str(), row.label(), "", row.scope()]
            };
            for (i, value) in fields.iter().enumerate() {
                if value.is_empty() {
                    continue;
                }
                let (l, r) = bounds[i];
                let ink = if selected && t.contrast {
                    t.on_accent
                } else if i == 0 {
                    t.text
                } else if i != 3 {
                    t.muted
                } else if !services {
                    t.blue
                } else {
                    match row.tab() {
                        1 => t.teal,
                        2 => t.muted,
                        _ => t.amber,
                    }
                };
                text(
                    value,
                    l,
                    r,
                    y,
                    y + p(34),
                    if i == 3 { 2 } else { 0 },
                    ink,
                    if i >= 2 { DT_RIGHT } else { DT_LEFT },
                );
            }
        }
        if total > 0 {
            text(
                &format!("{}–{} of {}", start + 1, end, total),
                p(20),
                w - p(226),
                h - p(135),
                h - p(100),
                2,
                t.muted,
                DT_LEFT,
            );
        }
        if start > 0 {
            text(
                "‹  Previous",
                w - p(215),
                w - p(110),
                h - p(135),
                h - p(100),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        if end < total {
            text(
                "Next  ›",
                w - p(110),
                w - p(18),
                h - p(135),
                h - p(100),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        if let Some(row) = c.current() {
            rounded(
                dc,
                rect(p(18), h - p(99), w - p(18), h - p(40)),
                p(12),
                t.panel,
                t.line,
            );
            let action = if row.pid > 0 {
                "Show process  ›"
            } else if row.source == Source::Folder {
                "Show in folder  ↗"
            } else {
                ""
            };
            let right = if action.is_empty() {
                w - p(102)
            } else {
                w - p(217)
            };
            text(
                &row.name,
                p(31),
                right,
                h - p(96),
                h - p(70),
                2,
                t.text,
                DT_LEFT,
            );
            let detail = if services && row.pid > 0 {
                if let Some(host) = a
                    .view
                    .snap
                    .as_ref()
                    .and_then(|s| s.rows.iter().find(|r| r.key.pid == row.pid))
                {
                    format!(
                        "{}    ·    {}    ·    PID {}",
                        row.detail, host.name, row.pid
                    )
                } else {
                    format!("{}    ·    PID {}", row.detail, row.pid)
                }
            } else {
                row.detail.clone()
            };
            text(
                &detail,
                p(31),
                right,
                h - p(70),
                h - p(44),
                0,
                t.muted,
                DT_LEFT,
            );
            if !action.is_empty() {
                text(
                    action,
                    w - p(150),
                    w - p(20),
                    h - p(99),
                    h - p(40),
                    2,
                    t.teal,
                    DT_CENTER,
                );
            }
            let x = if action.is_empty() {
                w - p(90)
            } else {
                w - p(212)
            };
            text(
                "Copy",
                x,
                x + p(62),
                h - p(99),
                h - p(40),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        let hint = if let Some((note, _)) = &a.notice {
            note.as_str()
        } else if let Some(issue) = c.data.issue {
            issue
        } else if services && c.current().is_some_and(|row| row.pid != 0) {
            "↑  ↓   Select     Enter   Show process     Ctrl+Shift+C   Copy entry"
        } else if services {
            "↑  ↓   Select     Ctrl+F   Search     Ctrl+Shift+C   Copy entry"
        } else {
            "Use Settings to see which apps start at sign-in."
        };
        text(
            hint,
            p(20),
            w - p(136),
            h - p(39),
            h,
            2,
            if c.data.issue.is_some() {
                t.amber
            } else {
                t.muted
            },
            DT_LEFT,
        );
        text(
            if c.query.is_empty() {
                "F6   Navigation"
            } else {
                "Esc   Clear"
            },
            w - p(132),
            w - p(19),
            h - p(39),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
