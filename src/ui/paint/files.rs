use super::*;
use crate::ui::files::Lookup;

impl Canvas<'_> {
    pub(super) unsafe fn file_users(&self, file: &Lookup) {
        let a = self.a;
        let (w, h, t, dc) = (a.width, a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        let label = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        let checked = file.checked.map_or_else(
            || "Checking file…".into(),
            |at| {
                let age = at.elapsed().as_secs();
                if age < 2 {
                    "Checked just now".into()
                } else {
                    format!("Checked {age} s ago")
                }
            },
        );
        label(
            &checked,
            p(140),
            w - p(75),
            p(9),
            p(39),
            2,
            t.muted,
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        label(
            "File users",
            p(19),
            w - p(300),
            p(52),
            p(100),
            1,
            t.text,
            DT_LEFT,
        );
        label(
            "Check again   F5",
            w - p(298),
            w - p(164),
            p(55),
            p(99),
            2,
            if file.result.is_some() {
                t.teal
            } else {
                t.muted
            },
            DT_CENTER,
        );
        rounded(
            dc,
            rect(w - p(158), p(61), w - p(18), p(93)),
            p(12),
            t.panel,
            t.edge,
        );
        label(
            "Choose file…",
            w - p(158),
            w - p(18),
            p(61),
            p(93),
            2,
            t.text,
            DT_CENTER,
        );
        rounded(
            dc,
            rect(p(18), p(103), w - p(18), p(165)),
            p(14),
            t.panel,
            t.line,
        );
        let name = file
            .path
            .file_name()
            .unwrap_or_else(|| file.path.as_os_str())
            .to_string_lossy();
        label(&name, p(31), w - p(180), p(108), p(136), 3, t.text, DT_LEFT);
        if let Some(parent) = file.path.parent() {
            label(
                &parent.to_string_lossy(),
                p(31),
                w - p(30),
                p(133),
                p(159),
                0,
                t.muted,
                DT_LEFT,
            );
        }
        let entries = file.entries();
        let n = entries.len();
        if matches!(file.result, Some(Ok(_))) {
            let count = if n == 1 {
                "1 result".into()
            } else {
                format!("{n} results")
            };
            label(
                &count,
                w - p(172),
                w - p(31),
                p(108),
                p(136),
                2,
                t.teal,
                DT_RIGHT,
            );
        }
        let page = a.file_page_size();
        let start = file.start(page);
        let end = (start + page).min(n);
        if n == 0 {
            let (title, detail) = match &file.result {
                None => (
                    "Looking for applications…",
                    "Windows is checking this file. You can return to Processes at any time.",
                ),
                Some(Err(message)) => ("Lookup unavailable", message.as_str()),
                Some(Ok(r)) if r.incomplete => (
                    "Incomplete results",
                    "Windows could not identify all applications. The file may still be in use.",
                ),
                Some(Ok(_)) => (
                    "No file users reported",
                    "Windows Restart Manager may miss some open files. Press F5 to check again.",
                ),
            };
            let mid = (h + p(80)) / 2;
            label(
                title,
                p(26),
                w - p(26),
                mid - p(39),
                mid,
                3,
                t.text,
                DT_CENTER,
            );
            label(
                detail,
                p(26),
                w - p(26),
                mid,
                mid + p(34),
                0,
                t.muted,
                DT_CENTER,
            );
        } else {
            for (s, l, r, align) in [
                ("Application or service", p(32), w / 2 - p(35), DT_LEFT),
                ("Executable", w / 2 - p(23), w - p(267), DT_LEFT),
                ("PID", w - p(263), w - p(169), DT_RIGHT),
                ("Live process", w - p(155), w - p(34), DT_RIGHT),
            ] {
                label(s, l, r, p(170), p(204), 2, t.muted, align);
            }
            self.fill(p(18), p(204), w - p(36), 1, t.line);
            for (offset, item) in entries[start..end].iter().enumerate() {
                let u = p(205) + offset as i32 * p(53);
                let b = u + p(53);
                let selected = start + offset == file.selected;
                if selected || offset % 2 == 0 {
                    self.fill(
                        p(18),
                        u,
                        w - p(36),
                        p(53),
                        if selected { t.selected } else { t.panel },
                    );
                }
                if selected {
                    self.fill(p(18), u, p(3), p(53), t.teal);
                }
                let fg = if selected && t.contrast {
                    t.on_accent
                } else {
                    t.text
                };
                let row = a
                    .view
                    .snap
                    .as_ref()
                    .and_then(|s| s.rows.iter().find(|r| r.key == item.key && r.key.born != 0));
                let exe = row.map_or("—", |r| r.name.as_str());
                let name = &item.name;
                let service = !item.service.is_empty();
                label(
                    name,
                    p(32),
                    w / 2 - p(35),
                    u,
                    if service { u + p(30) } else { b },
                    0,
                    fg,
                    DT_LEFT,
                );
                if service {
                    label(
                        &item.service,
                        p(32),
                        w / 2 - p(35),
                        u + p(26),
                        b,
                        2,
                        fg,
                        DT_LEFT,
                    );
                }
                label(exe, w / 2 - p(23), w - p(267), u, b, 0, fg, DT_LEFT);
                label(
                    &item.key.pid.to_string(),
                    w - p(263),
                    w - p(169),
                    u,
                    b,
                    0,
                    fg,
                    DT_RIGHT,
                );
                let live = row.is_some() && !a.stale();
                let color = if t.contrast {
                    fg
                } else if live {
                    t.blue
                } else {
                    t.muted
                };
                label(
                    if live {
                        "Show in tree  ›"
                    } else {
                        "Unavailable"
                    },
                    w - p(155),
                    w - p(34),
                    u,
                    b,
                    2,
                    color,
                    DT_RIGHT,
                );
            }
            if n > page {
                label(
                    &format!("{}–{end} of {n}", start + 1),
                    p(20),
                    p(175),
                    h - p(87),
                    h - p(44),
                    2,
                    t.muted,
                    DT_LEFT,
                );
                if start > 0 {
                    label(
                        "‹  Previous",
                        w - p(206),
                        w - p(107),
                        h - p(87),
                        h - p(44),
                        2,
                        t.teal,
                        DT_CENTER,
                    );
                }
                if end < n {
                    label(
                        "Next  ›",
                        w - p(106),
                        w - p(18),
                        h - p(87),
                        h - p(44),
                        2,
                        t.teal,
                        DT_CENTER,
                    );
                }
            }
        }
        self.fill(p(18), h - p(43), w - p(36), 1, t.line);
        let warning = matches!(&file.result,Some(Ok(r)) if r.incomplete);
        let hint = if warning {
            "Windows reported incomplete results."
        } else if n == 0 {
            "Drop a file here or press Ctrl+O to choose another file."
        } else {
            "↑  ↓   Select     Enter   Show in tree     ·     Windows may omit some file users."
        };
        label(
            hint,
            p(20),
            w - p(128),
            h - p(42),
            h,
            2,
            if warning { t.amber } else { t.muted },
            DT_LEFT,
        );
        label(
            "Esc   Back",
            w - p(125),
            w - p(20),
            h - p(42),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
