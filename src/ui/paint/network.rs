use super::*;
use crate::ui::network::{Network, TABS};

impl Canvas<'_> {
    pub(super) unsafe fn network_view(&self, n: &Network) {
        let a = self.a;
        let (w, h, t, dc) = (a.width, a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align);
        };
        let status = if n.pending.is_some() && (n.manual || n.last.is_none()) {
            "Refreshing…"
        } else if n.error.is_some() {
            "Unavailable"
        } else if n.hold {
            "Paused"
        } else {
            "Live   ·   2 s"
        };
        text(
            status,
            p(145),
            w - p(77),
            p(9),
            p(39),
            2,
            if n.error.is_some() { t.amber } else { t.teal },
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        text("Network", p(19), p(139), p(52), p(100), 1, t.text, DT_LEFT);
        let name = format!("{}    ·    PID {}", n.name, n.key.pid);
        text(&name, p(147), w - p(234), p(56), p(98), 0, t.muted, DT_LEFT);
        text(
            "Refresh   F5",
            w - p(232),
            w - p(124),
            p(55),
            p(99),
            2,
            t.teal,
            DT_CENTER,
        );
        rounded(
            dc,
            rect(w - p(123), p(61), w - p(18), p(93)),
            p(12),
            t.panel,
            t.edge,
        );
        text(
            if n.hold { "Resume" } else { "Pause" },
            w - p(123),
            w - p(18),
            p(61),
            p(93),
            2,
            t.text,
            DT_CENTER,
        );

        let step = |i: usize| p(18) + (w - p(36)) * i as i32 / 4;
        rounded(
            dc,
            rect(p(18), p(107), w - p(18), p(147)),
            p(13),
            t.panel,
            t.line,
        );
        for (i, label) in TABS.iter().enumerate() {
            let (l, r) = (step(i), step(i + 1));
            let active = i == n.tab;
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
                &format!("{label}    {}", n.count(i)),
                l,
                r,
                p(107),
                p(147),
                2,
                if active {
                    t.selection_ink(true, t.teal)
                } else {
                    t.muted
                },
                DT_CENTER,
            );
        }
        let page = a.network_page();
        let data = n.entries();
        let start = n.selected / page * page;
        let end = (start + page).min(data.len());
        let mid = w / 2 - p(15);
        let left = p(114);
        let right = w - p(158);
        let columns = [
            (p(31), left - p(8)),
            (left, mid - p(12)),
            (mid, right - p(8)),
            (right, w - p(29)),
        ];
        for (i, title) in ["Protocol", "Local endpoint", "Remote endpoint", "State"]
            .iter()
            .enumerate()
        {
            let (l, r) = columns[i];
            text(
                title,
                l,
                r,
                p(149),
                p(181),
                2,
                t.muted,
                if i == 3 { DT_RIGHT } else { DT_LEFT },
            );
        }
        self.fill(p(18), p(180), w - p(36), 1, t.line);
        if data.is_empty() {
            let (title, description) = if let Some(error) = n.error {
                (error, "Press F5 to retry or Esc to return to Processes.")
            } else if n.last.is_none() && n.pending.is_some() {
                (
                    "Reading endpoints…",
                    "Checking the selected process with Windows.",
                )
            } else if !n.result.missing.is_empty() {
                (
                    "Incomplete network data",
                    "Windows could not read all four endpoint tables.",
                )
            } else if n.count(0) > 0 {
                (
                    "No matching endpoints",
                    "Choose All to see the other endpoints.",
                )
            } else {
                (
                    "No endpoints reported",
                    "This process has no TCP or UDP endpoints in the latest snapshot.",
                )
            };
            let y = (p(181) + h - p(141)) / 2;
            text(title, p(23), w - p(23), y - p(36), y, 3, t.text, DT_CENTER);
            text(
                description,
                p(23),
                w - p(23),
                y,
                y + p(36),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        for (offset, row) in data[start..end].iter().enumerate() {
            let y = p(181) + offset as i32 * p(34);
            let selected = start + offset == n.selected;
            if selected || offset % 2 == 0 {
                self.fill(
                    p(18),
                    y,
                    w - p(36),
                    p(34),
                    if selected && t.contrast {
                        t.selected
                    } else if selected {
                        mix(t.panel, t.teal, 18)
                    } else {
                        t.panel
                    },
                );
            }
            if selected {
                self.fill(p(18), y, p(3), p(34), t.selection_ink(true, t.teal));
            }
            let local = row.local.to_string();
            let remote = row.remote.map_or_else(|| "—".into(), |v| v.to_string());
            for (i, label) in [row.protocol(), &local, &remote, row.status()]
                .iter()
                .enumerate()
            {
                let (l, r) = columns[i];
                let color = match i {
                    0 => t.muted,
                    3 if row.status() == "Established" => t.teal,
                    3 => t.blue,
                    _ => t.text,
                };
                text(
                    label,
                    l,
                    r,
                    y,
                    y + p(34),
                    if i == 0 || i == 3 { 2 } else { 0 },
                    t.selection_ink(selected, color),
                    if i == 3 { DT_RIGHT } else { DT_LEFT },
                );
            }
        }
        let pages = if data.is_empty() {
            "".into()
        } else {
            format!("{}–{} of {}", start + 1, end, data.len())
        };
        text(
            &pages,
            p(20),
            w - p(226),
            h - p(141),
            h - p(105),
            2,
            t.muted,
            DT_LEFT,
        );
        if start > 0 {
            text(
                "‹  Previous",
                w - p(215),
                w - p(110),
                h - p(141),
                h - p(105),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        if end < data.len() {
            text(
                "Next  ›",
                w - p(110),
                w - p(18),
                h - p(141),
                h - p(105),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        if let Some(row) = n.current() {
            rounded(
                dc,
                rect(p(18), h - p(103), w - p(18), h - p(41)),
                p(12),
                t.panel,
                t.line,
            );
            let remote = row.remote.map_or_else(
                || {
                    if row.kind == crate::network::Kind::Udp {
                        "UDP peer unavailable"
                    } else {
                        "Waiting for connections"
                    }
                    .into()
                },
                |v| v.to_string(),
            );
            for (i, (key, val)) in [("Local", row.local.to_string()), ("Remote", remote)]
                .iter()
                .enumerate()
            {
                let y = h - p(99) + i as i32 * p(27);
                text(key, p(31), p(104), y, y + p(27), 2, t.muted, DT_LEFT);
                text(val, p(106), w - p(116), y, y + p(27), 0, t.text, DT_LEFT);
            }
            text(
                "Copy",
                w - p(114),
                w - p(18),
                h - p(103),
                h - p(41),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        let missing = &n.result.missing;
        let hint = if !missing.is_empty() {
            format!("Unavailable tables  ·  {}", missing.join(", "))
        } else if let Some((note, _)) = &a.notice {
            note.clone()
        } else {
            "←  →   Filter      ↑  ↓   Select      Space   Pause / resume      Ctrl+C   Copy".into()
        };
        text(
            &hint,
            p(20),
            w - p(118),
            h - p(40),
            h,
            2,
            if missing.is_empty() { t.muted } else { t.amber },
            DT_LEFT,
        );
        text(
            "Esc   Back",
            w - p(115),
            w - p(19),
            h - p(40),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
