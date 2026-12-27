use super::*;
use crate::ui::family::{Family, METRICS, ROW_HEIGHT, ROW_TOP};

impl Canvas<'_> {
    pub(super) unsafe fn family_view(&self, v: &Family) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        let stale = a.stale();
        let count = v.members.len();
        let status = if stale {
            "Waiting for fresh data".to_owned()
        } else if count == 0 {
            "Process no longer available".into()
        } else {
            let unit = if count == 1 { "process" } else { "processes" };
            format!("{count} {unit}    ·    Last 60 s")
        };
        self.perf_header(&status);
        text(
            "Family usage",
            p(19),
            p(194),
            p(48),
            p(101),
            1,
            t.text,
            DT_LEFT,
        );
        text(
            &v.name,
            p(198),
            w - p(213),
            p(49),
            p(101),
            3,
            t.muted,
            DT_LEFT,
        );
        text(
            &format!("PID {}", v.root.pid),
            w - p(207),
            w - p(113),
            p(49),
            p(101),
            2,
            t.muted,
            DT_RIGHT,
        );
        text(
            "Close   ×",
            w - p(103),
            w - p(18),
            p(55),
            p(98),
            2,
            t.teal,
            DT_RIGHT,
        );
        let Some(s) = a.view.snap.as_ref() else {
            return;
        };
        if count == 0 || stale {
            let message = if stale {
                "Waiting for a fresh process sample…"
            } else if s.fallback {
                "The original process could not be verified. Press F5 to retry."
            } else {
                "The original process has exited. Choose another in All processes."
            };
            text(
                message,
                p(23),
                w - p(23),
                p(110),
                h - p(50),
                3,
                t.muted,
                DT_CENTER,
            );
            return;
        }
        let colors = [t.teal, t.blue, t.amber, t.teal];
        let labels = ["CPU", "Working set", "Read I/O", "Write I/O"];
        let span = w - p(36);
        let shape = |i: i32| p(18) + span * i / 4;
        for i in 0..4 {
            let x = shape(i as i32) + if i == 0 { 0 } else { p(5) };
            let end = shape(i as i32 + 1) - if i == 3 { 0 } else { p(5) };
            let ink = colors[i];
            let active = v.sort == i;
            let surface = if t.contrast {
                t.panel
            } else {
                mix(t.panel, ink, if active { 8 } else { 3 })
            };
            rounded(
                dc,
                rect(x, p(103), end, p(199)),
                p(15),
                surface,
                if active { ink } else { t.edge },
            );
            text(
                labels[i],
                x + p(14),
                end - p(8),
                p(109),
                p(131),
                2,
                t.muted,
                DT_LEFT,
            );
            text(
                &v.totals[i].label(i),
                x + p(14),
                end - p(7),
                p(130),
                p(158),
                3,
                ink,
                DT_LEFT,
            );
            let base = p(187);
            let left = x + p(15);
            let right = end - p(15);
            self.fill(left, base, right - left, 1, t.edge);
            let max = v
                .history
                .iter()
                .filter_map(|(_, m)| m[i])
                .fold(1.0_f64, f64::max);
            let mut points = Vec::with_capacity(v.history.len() + 2);
            for (at, m) in &v.history {
                let Some(value) = m[i] else {
                    self.plot(&mut points, base, ink, surface);
                    continue;
                };
                let age = s.at.saturating_duration_since(*at).as_secs_f64();
                points.push(POINT {
                    x: right - ((right - left) as f64 * age / 60.).round() as i32,
                    y: base - (p(22) as f64 * value / max).round() as i32,
                });
            }
            self.plot(&mut points, base, ink, surface);
        }
        let cols = a.family_columns();
        let top = p(ROW_TOP);
        let step = p(ROW_HEIGHT);
        let size = a.family_size();
        let first = v.first(size);
        rounded(
            dc,
            rect(p(18), p(210), w - p(18), top - p(2)),
            p(12),
            t.panel,
            t.line,
        );
        text("Process", p(31), cols[0], p(210), top, 2, t.muted, DT_LEFT);
        text("PID", cols[0], cols[1], p(210), top, 2, t.muted, DT_RIGHT);
        for i in 0..4 {
            let active = v.sort == i;
            let heading = if active {
                format!("{} ↓", labels[i])
            } else {
                labels[i].into()
            };
            text(
                &heading,
                cols[i + 1],
                cols[i + 2],
                p(210),
                top,
                2,
                if active { colors[i] } else { t.muted },
                DT_RIGHT,
            );
        }
        for (n, &id) in v.members.iter().skip(first).take(size).enumerate() {
            let row = &s.rows[id];
            let selected = v.selected == Some(first + n);
            let y = top + step * n as i32;
            let b = y + step;
            if selected {
                let bg = if t.contrast {
                    t.selected
                } else {
                    mix(t.bg, colors[v.sort], 13)
                };
                rounded(dc, rect(p(18), y, w - p(18), b), p(10), bg, bg);
                self.fill(
                    p(19),
                    y + p(7),
                    p(3),
                    step - p(14),
                    if t.contrast {
                        t.on_accent
                    } else {
                        colors[v.sort]
                    },
                );
            }
            let high = selected && t.contrast;
            let ink = if high { t.on_accent } else { t.text };
            let root = row.key == v.root;
            let x = if root {
                text(
                    "ROOT",
                    p(31),
                    p(75),
                    y,
                    b,
                    2,
                    if high { ink } else { t.teal },
                    DT_LEFT,
                );
                p(78)
            } else {
                p(31)
            };
            text(&row.name, x, cols[0] + p(10), y, b, 0, ink, DT_LEFT);
            text(
                &row.key.pid.to_string(),
                cols[0] + p(12),
                cols[1],
                y,
                b,
                0,
                if high { ink } else { t.muted },
                DT_RIGHT,
            );
            for (i, col) in METRICS.iter().enumerate() {
                text(
                    &row.label(*col),
                    cols[i + 1] + p(3),
                    cols[i + 2],
                    y,
                    b,
                    0,
                    if !high && v.sort == i { colors[i] } else { ink },
                    DT_RIGHT,
                );
            }
        }
        self.fill(p(18), h - p(73), w - p(36), 1, t.line);
        let summary = if let Some(row) = v
            .selected
            .and_then(|i| v.members.get(i))
            .map(|&id| &s.rows[id])
        {
            let role = if row.key == v.root {
                "Root process".into()
            } else {
                format!("Parent PID {}", row.parent)
            };
            text(
                "Show in tree  ›",
                w - p(158),
                w - p(20),
                h - p(69),
                h - p(36),
                2,
                t.teal,
                DT_RIGHT,
            );
            format!("{}    ·    PID {}    ·    {role}", row.name, row.key.pid)
        } else {
            "Selection exited. Select a process to inspect it.".into()
        };
        text(
            &summary,
            p(21),
            w - p(167),
            h - p(69),
            h - p(36),
            2,
            t.text,
            DT_LEFT,
        );
        let hint = if v.uncertain {
            "Unverified child links excluded.  ≥  Partial total"
        } else if v.totals.iter().any(|r| r.partial && r.value.is_some()) {
            "≥  Partial total    ·    Shared memory may count more than once"
        } else if v.totals[2].value.is_none() {
            "Waiting for I/O readings    ·    F5 to refresh"
        } else {
            "Select a metric to rank    ·    Shared pages can count twice"
        };
        text(
            hint,
            p(21),
            w - p(164),
            h - p(36),
            h - p(6),
            0,
            t.muted,
            DT_LEFT,
        );
        text(
            &format!("{}–{} of {count}", first + 1, (first + size).min(count)),
            w - p(158),
            w - p(20),
            h - p(36),
            h - p(6),
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
