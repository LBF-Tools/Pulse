use super::*;
use crate::ui::app_history::History;

fn bytes(value: u64) -> String {
    match value {
        0 => "0".into(),
        1..=1048575 => format!("{:.0} KiB", value as f64 / 1024.),
        1048576..=1073741823 => format!("{:.1} MiB", value as f64 / 1048576.),
        _ => format!("{:.2} GiB", value as f64 / 1073741824.),
    }
}
fn amount(value: Option<u64>) -> String {
    value.map_or_else(|| "—".into(), bytes)
}

impl Canvas<'_> {
    pub(super) unsafe fn app_history_view(&self, v: &History) {
        let a = self.a;
        let Some(log) = a.app_log.as_ref() else {
            return;
        };
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        let seconds = log.start.zip(log.at).map_or(0, |(start, at)| {
            at.saturating_duration_since(start).as_secs()
        });
        let stale = a.stale();
        let state = if stale {
            "Waiting for fresh data"
        } else {
            "Recording"
        };
        self.perf_header(&format!(
            "{state}    ·    {}:{:02}    ·    {} apps",
            seconds / 60,
            seconds % 60,
            log.entries.len()
        ));
        text(
            "App history",
            p(19),
            p(186),
            p(52),
            p(100),
            1,
            t.text,
            DT_LEFT,
        );
        rounded(
            dc,
            a.search_box(),
            p(12),
            t.panel,
            if GetFocus() == a.edit { t.teal } else { t.edge },
        );
        text(
            "Reset",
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
            "Stop & clear",
            w - p(137),
            w - p(18),
            p(61),
            p(93),
            2,
            t.text,
            DT_CENTER,
        );
        let cols = a.history_columns();
        rounded(
            dc,
            rect(p(18), p(107), w - p(18), p(147)),
            p(13),
            t.panel,
            t.line,
        );
        text(
            "Executable",
            p(30),
            cols[0],
            p(107),
            p(147),
            2,
            t.muted,
            DT_LEFT,
        );
        for (i, s) in ["CPU time", "Private Δ", "Peak RAM", "Live / seen"]
            .iter()
            .enumerate()
        {
            let active = v.sort == i;
            let label = if active {
                format!("{s} ↓")
            } else {
                s.to_string()
            };
            text(
                &label,
                cols[i],
                cols[i + 1] - p(4),
                p(107),
                p(147),
                2,
                if active { t.teal } else { t.muted },
                DT_RIGHT,
            );
        }
        let size = a.history_size();
        let first = v.first(size);
        for (n, &id) in v.order.iter().skip(first).take(size).enumerate() {
            let e = &log.entries[id];
            let y = p(149) + n as i32 * p(35);
            let b = y + p(35);
            let selected = first + n == v.selected;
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
                    p(21),
                    if high { t.on_accent } else { t.teal },
                );
            }
            let fg = if high {
                t.on_accent
            } else if e.live == 0 {
                t.muted
            } else {
                t.text
            };
            text(&e.name, p(30), cols[0] - p(4), y, b, 0, fg, DT_LEFT);
            let (change, color) = match e.change() {
                Some(x) if x > 0 => (format!("+{}", bytes(x as u64)), t.amber),
                Some(x) if x < 0 => (format!("−{}", bytes((-x) as u64)), t.teal),
                Some(_) => ("0".to_string(), fg),
                None => ("—".to_string(), fg),
            };
            for (i, s) in [
                e.time(),
                change,
                amount(e.peak),
                format!("{} / {}", e.live, e.instances),
            ]
            .iter()
            .enumerate()
            {
                text(
                    s,
                    cols[i],
                    cols[i + 1] - p(4),
                    y,
                    b,
                    0,
                    if i == 1 && !high { color } else { fg },
                    DT_RIGHT,
                );
            }
            if e.live > 0 && !stale {
                text(
                    "›",
                    cols[4],
                    w - p(18),
                    y,
                    b,
                    1,
                    if high { fg } else { t.teal },
                    DT_CENTER,
                );
            }
        }
        self.fill(p(18), h - p(102), w - p(36), 1, t.line);
        if let Some(&id) = v.order.get(v.selected) {
            let e = &log.entries[id];
            let detail = if e.live > 0 {
                format!(
                    "Private memory    {}  →  {}",
                    amount(e.initial),
                    amount(e.private)
                )
            } else {
                let ago = e.last_seen.map_or(0, |t| t.elapsed().as_secs());
                format!("Exited    ·    Last seen {}:{:02} ago", ago / 60, ago % 60)
            };
            text(
                &e.name,
                p(22),
                w - p(166),
                h - p(99),
                h - p(72),
                0,
                t.text,
                DT_LEFT,
            );
            text(
                &detail,
                p(22),
                w - p(166),
                h - p(73),
                h - p(43),
                2,
                t.muted,
                DT_LEFT,
            );
            if e.live > 0 && !stale {
                text(
                    "Processes   ↵",
                    w - p(160),
                    w - p(22),
                    h - p(102),
                    h - p(42),
                    0,
                    t.teal,
                    DT_RIGHT,
                );
            }
        } else {
            text(
                if log.start.is_none() {
                    "Waiting for a sample…"
                } else {
                    "No matching apps"
                },
                p(20),
                w - p(20),
                p(149),
                h - p(102),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        self.fill(0, h - p(41), w, 1, t.line);
        let (hint, color) = if log.limited {
            (
                "History full    ·    Reset to include new executable names".to_owned(),
                t.amber,
            )
        } else if log.unknown > 0 {
            (
                format!(
                    "{} unverified processes skipped    ·    Recording across pages",
                    log.unknown
                ),
                t.muted,
            )
        } else {
            (
                "Recording across pages    ·    Minimize or lock clears history".to_owned(),
                t.muted,
            )
        };
        text(&hint, p(22), w - p(143), h - p(41), h, 2, color, DT_LEFT);
        text(
            &format!(
                "{} of {}",
                (v.selected + 1).min(v.order.len()),
                v.order.len()
            ),
            w - p(141),
            w - p(22),
            h - p(41),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
