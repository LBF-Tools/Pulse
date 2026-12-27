use super::*;
use crate::watch::memory::History;

fn size(bytes: u64) -> String {
    let mib = bytes as f64 / 1048576.;
    if mib >= 1048576. {
        format!("{:.2} TiB", mib / 1048576.)
    } else if mib >= 1024. {
        format!("{:.1} GiB", mib / 1024.)
    } else if bytes > 0 && mib < 1. {
        "<1 MiB".into()
    } else {
        format!("{mib:.0} MiB")
    }
}

fn change(delta: i128, elapsed: Duration) -> String {
    let n = delta.unsigned_abs() as f64;
    let seconds = elapsed.as_secs_f64().round() as u64;
    if delta == 0 {
        return format!("No change in {seconds} s");
    }
    let sign = if delta < 0 { "−" } else { "+" };
    let amount = if n < 1048576. {
        format!("{:.0} KiB", n / 1024.)
    } else if n < 1073741824. {
        format!("{:.1} MiB", n / 1048576.)
    } else {
        format!("{:.2} GiB", n / 1073741824.)
    };
    format!("{sign}{amount} in {seconds} s")
}

impl Canvas<'_> {
    pub(super) unsafe fn memory_view(&self, history: &History) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, bounds: RECT, font: usize, color, align| {
            draw(dc, s, bounds, a.fonts[font], color, align)
        };
        let live = history.latest().is_some();
        let status = if live {
            "Live   ·   2 s"
        } else if history.points.is_empty() {
            "Sampling…"
        } else {
            "Unavailable   ·   Retry F5"
        };
        text(
            status,
            rect(p(126), p(8), w - p(72), p(40)),
            2,
            if live { t.teal } else { t.muted },
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        text(
            "Memory",
            rect(p(19), p(53), w - p(165), p(94)),
            1,
            t.text,
            DT_LEFT,
        );
        text(
            "‹  Overview",
            rect(w - p(165), p(53), w - p(20), p(94)),
            2,
            t.teal,
            DT_RIGHT,
        );
        let tall = h >= p(420);
        let wide = w >= p(640);
        let bottom = h - p(if tall { 146 } else { 67 });
        let now = history.points.back().map(|p| p.0);
        let span = history.points.front().zip(now).map_or(5., |(p, now)| {
            now.saturating_duration_since(p.0)
                .as_secs_f64()
                .clamp(5., 60.)
        });
        if wide {
            text(
                &format!("Last {span:.0} s    ·    0–100%"),
                rect(p(145), p(53), w - p(145), p(94)),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        let top = p(if tall { 207 } else { 177 });
        for commit in [false, true] {
            let (left, right, color, title) = if commit {
                (w / 2 + p(6), w - p(18), t.teal, "Committed")
            } else {
                (p(18), w / 2 - p(6), t.blue, "Physical RAM")
            };
            rounded(
                dc,
                rect(left, p(100), right, bottom),
                p(16),
                t.panel,
                t.line,
            );
            let x = left + p(if wide { 16 } else { 11 });
            let end = right - p(if wide { 16 } else { 11 });
            let (value, ratio, remaining) = if let Some(s) = history.latest() {
                let (used, total) = s.usage(commit);
                (
                    format!("{} / {}", size(used), size(total)),
                    format!("{:.1}%", s.percent(commit)),
                    size(total.saturating_sub(used)),
                )
            } else {
                ("—".into(), "—".into(), "—".into())
            };
            let y = if tall { 113 } else { 105 };
            text(
                title,
                rect(x, p(y), end - p(57), p(y + 24)),
                2,
                t.text,
                DT_LEFT,
            );
            text(&ratio, rect(x, p(y), end, p(y + 24)), 2, color, DT_RIGHT);
            text(
                &value,
                rect(x, p(y + 23), end, top - p(26)),
                if wide && tall { 1 } else { 2 },
                color,
                DT_LEFT,
            );
            if let Some((bytes, elapsed)) = history.change(commit) {
                text(
                    &change(bytes, elapsed),
                    rect(x, top - p(27), end, top - p(4)),
                    0,
                    t.muted,
                    DT_LEFT,
                );
            }
            let base = bottom - p(if tall { 44 } else { 32 });
            if let Some(now) = now {
                self.history_curve(
                    history.graph(),
                    rect(x, top, end, base),
                    (now, span),
                    100.,
                    !commit,
                    color,
                );
            }
            text(
                if commit { "Remaining" } else { "Available" },
                rect(x, base + p(3), end - p(82), bottom),
                0,
                t.muted,
                DT_LEFT,
            );
            text(
                &remaining,
                rect(x, base + p(3), end, bottom),
                2,
                t.text,
                DT_RIGHT,
            );
        }
        let Some(s) = history.latest() else { return };
        let row = if tall { bottom + p(10) } else { bottom + p(4) };
        let step = (w - p(36)) / 4;
        for (i, (label, value)) in [
            ("System cache", s.cache),
            ("Paged pool", s.paged),
            ("Nonpaged pool", s.nonpaged),
            ("Peak commit", s.peak),
        ]
        .into_iter()
        .enumerate()
        {
            let x = p(19) + i as i32 * step;
            if i > 0 {
                self.fill(x, row + p(9), 1, p(38), t.line);
            }
            text(
                label,
                rect(x, row, x + step, row + p(26)),
                0,
                t.muted,
                DT_CENTER,
            );
            text(
                &size(value),
                rect(x, row + p(25), x + step, row + p(54)),
                if wide { 3 } else { 2 },
                t.text,
                DT_CENTER,
            );
        }
        if tall {
            let y = h - p(63);
            self.fill(p(18), y, w - p(36), 1, t.line);
            let step = (w - p(36)) / 3;
            for (i, (name, n)) in [
                ("Processes", s.processes),
                ("Threads", s.threads),
                ("Handles", s.handles),
            ]
            .into_iter()
            .enumerate()
            {
                let x = p(18) + i as i32 * step;
                text(
                    &format!("{n}  {name}"),
                    rect(x, y, x + step, h),
                    2,
                    t.muted,
                    DT_CENTER,
                );
            }
        }
    }
}

#[test]
fn trend_text_includes_direction_and_duration() {
    let dt = Duration::from_secs(8);
    assert_eq!(change(-4096, dt), "−4 KiB in 8 s");
    assert_eq!(change(3 << 19, dt), "+1.5 MiB in 8 s");
    assert_eq!(change(0, dt), "No change in 8 s");
}

#[test]
fn memory_units_distinguish_small_pools_from_empty() {
    assert_eq!(size(0), "0 MiB");
    assert_eq!(size(4096), "<1 MiB");
    assert_eq!(size(128 << 20), "128 MiB");
    assert_eq!(size(3 << 29), "1.5 GiB");
    assert_eq!(size(1 << 40), "1.00 TiB");
}
