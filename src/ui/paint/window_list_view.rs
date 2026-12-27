use super::*;
use crate::ui::window_list::{Windows, TABS};

impl Canvas<'_> {
    pub(super) unsafe fn window_list_view(&self, v: &Windows) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        self.perf_header(if v.owner.is_some() {
            ""
        } else if v.pending.is_some() {
            "Refreshing…"
        } else if v.unavailable {
            "Unavailable"
        } else {
            "Live    ·    Every 3 seconds"
        });
        if let Some((key, name)) = &v.owner {
            let r = a.owner_chip();
            let bg = if t.contrast {
                t.panel
            } else {
                mix(t.panel, t.teal, 10)
            };
            rounded(dc, r, p(14), bg, t.edge);
            text(
                name,
                r.left + p(13),
                r.right - p(131),
                r.top,
                r.bottom,
                2,
                t.text,
                DT_LEFT,
            );
            text(
                &format!("PID {}", key.pid),
                r.right - p(128),
                r.right - p(36),
                r.top,
                r.bottom,
                2,
                t.teal,
                DT_RIGHT,
            );
            text(
                "×",
                r.right - p(33),
                r.right - p(3),
                r.top,
                r.bottom,
                0,
                t.text,
                DT_CENTER,
            );
        }
        text("Windows", p(19), p(180), p(52), p(100), 1, t.text, DT_LEFT);
        rounded(
            dc,
            a.search_box(),
            p(12),
            t.panel,
            if GetFocus() == a.edit { t.teal } else { t.edge },
        );
        text(
            "Refresh   F5",
            w - p(127),
            w - p(18),
            p(55),
            p(99),
            2,
            t.teal,
            DT_CENTER,
        );
        let edge = |i: usize| p(18) + (w - p(36)) * i as i32 / 3;
        rounded(
            dc,
            rect(p(18), p(108), w - p(18), p(146)),
            p(12),
            t.panel,
            t.line,
        );
        for (i, label) in TABS.iter().enumerate() {
            let (left, right) = (edge(i), edge(i + 1));
            let ink = if i == v.tab {
                let base = if t.contrast {
                    t.selected
                } else {
                    mix(t.panel, t.teal, 15)
                };
                rounded(
                    dc,
                    rect(left + p(3), p(111), right - p(3), p(143)),
                    p(10),
                    base,
                    base,
                );
                if t.contrast {
                    t.on_accent
                } else {
                    t.teal
                }
            } else {
                t.muted
            };
            text(
                &format!("{label}    {}", v.totals[i]),
                left,
                right,
                p(108),
                p(146),
                2,
                ink,
                DT_CENTER,
            );
        }
        let cols = [p(30), w - p(372), w - p(208), w - p(128), w - p(23)];
        for (i, label) in ["Window title", "Process", "PID", "Status"]
            .iter()
            .enumerate()
        {
            text(
                label,
                cols[i],
                cols[i + 1] - p(8),
                p(146),
                p(181),
                2,
                t.muted,
                DT_LEFT,
            );
        }
        let size = a.window_page_size();
        let first = v.first(size);
        let count = v.visible.len();
        let end = (first + size).min(count);
        if count == 0 {
            let msg = if v.unavailable {
                "Unable to list windows. Press F5 to retry."
            } else if v.last.is_none() {
                "Finding windows…"
            } else if v.totals[0] > 0 {
                "No windows in this category."
            } else if let Some((key, _)) = &v.owner {
                if !v.rows.iter().any(|e| e.window.target.owner == *key) {
                    "No visible windows for this process. Clear the PID filter to show all."
                } else {
                    "No matching windows. Press Esc to clear search."
                }
            } else if v.rows.is_empty() {
                "No other visible windows."
            } else {
                "No matching windows. Press Esc to clear search."
            };
            text(
                msg,
                p(18),
                w - p(18),
                p(181),
                h - p(132),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        for (i, &index) in v.visible[first..end].iter().enumerate() {
            let e = &v.rows[index];
            let y = p(181) + i as i32 * p(38);
            let b = y + p(36);
            let selected = v.selected == Some(first + i);
            let high = selected && t.contrast;
            if selected {
                let base = if high {
                    t.selected
                } else {
                    mix(t.bg, t.teal, 15)
                };
                rounded(dc, rect(p(18), y, w - p(18), b), p(10), base, base);
                self.fill(
                    p(19),
                    y + p(7),
                    p(3),
                    p(22),
                    if high { t.on_accent } else { t.teal },
                );
            }
            let fg = if high { t.on_accent } else { t.text };
            let (status, ink, icon) = if e.window.hung {
                ("Hung", t.amber, "\u{e7ba}")
            } else if e.window.minimized {
                ("Minimized", t.muted, "\u{e921}")
            } else {
                ("Running", t.teal, "\u{e922}")
            };
            let ink = if high { fg } else { ink };
            text(icon, cols[0], p(53), y, b, 4, ink, DT_LEFT);
            text(
                &e.window.title,
                p(57),
                cols[1] - p(14),
                y,
                b,
                0,
                fg,
                DT_LEFT,
            );
            text(&e.process, cols[1], cols[2] - p(8), y, b, 0, fg, DT_LEFT);
            text(
                &e.window.target.owner.pid.to_string(),
                cols[2],
                cols[3] - p(8),
                y,
                b,
                0,
                fg,
                DT_LEFT,
            );
            text(status, cols[3], cols[4], y, b, 2, ink, DT_LEFT);
        }
        let range = if count == 0 {
            "0 windows".into()
        } else {
            format!("{}–{end} of {count}", first + 1)
        };
        text(
            &range,
            p(24),
            w - p(190),
            h - p(132),
            h - p(100),
            2,
            t.muted,
            DT_LEFT,
        );
        for (label, l, r, enabled) in [
            ("Previous", 188, 100, first > 0),
            ("Next", 100, 18, end < count),
        ] {
            text(
                label,
                w - p(l),
                w - p(r),
                h - p(132),
                h - p(100),
                2,
                if enabled { t.teal } else { t.muted },
                DT_CENTER,
            );
        }
        let row = v.current();
        let verified = row.is_some_and(|e| e.window.target.owner.born != 0);
        let title = row.map_or("Select a window", |e| e.window.title.as_str());
        let owner = row.and_then(|e| {
            let key = e.window.target.owner;
            a.view
                .snap
                .as_ref()?
                .rows
                .iter()
                .find(|r| r.key == key && key.born != 0)
        });
        text(
            title,
            p(23),
            w - p(296),
            h - p(97),
            h - p(73),
            2,
            t.text,
            DT_LEFT,
        );
        if let Some(process) = owner.filter(|_| !a.stale()) {
            let stats = format!(
                "Process CPU  {}     ·     Working set  {}",
                process.label(2),
                process.label(3)
            );
            text(
                &stats,
                p(23),
                w - p(296),
                h - p(74),
                h - p(49),
                0,
                t.muted,
                DT_LEFT,
            );
        }
        for (label, l, r, primary, enabled) in [
            ("Show in tree", 284, 149, false, verified),
            (
                "Switch to",
                144,
                18,
                true,
                verified && row.is_some_and(|e| !e.window.hung),
            ),
        ] {
            let active = primary && enabled;
            let surface = if active { t.teal } else { t.panel };
            rounded(
                dc,
                rect(w - p(l), h - p(91), w - p(r), h - p(53)),
                p(12),
                surface,
                if active { surface } else { t.edge },
            );
            text(
                label,
                w - p(l),
                w - p(r),
                h - p(91),
                h - p(53),
                2,
                if active {
                    t.on_accent
                } else if enabled {
                    t.text
                } else {
                    t.muted
                },
                DT_CENTER,
            );
        }
        self.fill(0, h - p(44), w, 1, t.line);
        let (hint, ink) = if let Some((msg, _)) = &a.notice {
            (msg.as_str(), t.amber)
        } else if v.lost {
            (
                "Selection no longer available. Select another window.",
                t.amber,
            )
        } else if row.is_some() && !verified {
            ("Cannot verify the owner of this window.", t.amber)
        } else {
            ("Enter   Switch to       Ctrl+T   Show in tree       Ctrl+W   Close window       Ctrl+F   Search",t.muted)
        };
        text(hint, p(23), w - p(18), h - p(44), h, 2, ink, DT_LEFT);
    }
}
