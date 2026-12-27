use super::*;
use crate::watch::traffic::History;

fn rate(bytes: f64) -> String {
    let mut value = bytes;
    for unit in ["B/s", "KiB/s", "MiB/s", "GiB/s", "TiB/s"] {
        if value < 1024. || unit == "TiB/s" {
            return if unit == "B/s" || value >= 100. {
                format!("{value:.0} {unit}")
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1024.;
    }
    unreachable!()
}

impl Canvas<'_> {
    pub(super) unsafe fn traffic_view(&self, history: &History) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        let available = history.available();
        let latest = history.points.back().map(|p| p.1).unwrap_or_default();
        let live = latest.iter().any(Option::is_some);
        let status = if live {
            "Live   ·   1 s"
        } else if history.points.len() < 2 {
            "Measuring…"
        } else {
            "No rates   ·   Retry F5"
        };
        text(
            status,
            p(126),
            w - p(72),
            p(8),
            p(40),
            2,
            if live { t.teal } else { t.muted },
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        text(
            "Disk and network",
            p(19),
            w - p(165),
            p(51),
            p(94),
            1,
            t.text,
            DT_LEFT,
        );
        text(
            "‹  Overview",
            w - p(165),
            w - p(20),
            p(53),
            p(94),
            2,
            t.teal,
            DT_RIGHT,
        );
        let step = (h - p(126)) / 2;
        for (i, (name, labels)) in [
            ("Disk", ["Read", "Write"]),
            ("Network", ["Receive", "Send"]),
        ]
        .into_iter()
        .enumerate()
        {
            let y = p(95) + step * i as i32;
            let bottom = y + step - p(7);
            let cy = (y + bottom) / 2;
            let left = p(218);
            let right = w - p(32);
            let top = y + p(25);
            let base = bottom - p(12);
            rounded(
                dc,
                rect(p(18), y, w - p(18), bottom),
                p(14),
                t.panel,
                t.line,
            );
            let title = if available[i] || history.points.is_empty() {
                name
            } else if i == 0 {
                "Disk unavailable"
            } else {
                "No active interface"
            };
            text(
                title,
                p(32),
                left - p(10),
                cy - p(36),
                cy - p(12),
                2,
                t.text,
                DT_LEFT,
            );
            let peak = history
                .points
                .iter()
                .filter_map(|(_, r)| r[i])
                .flatten()
                .fold(0., f64::max);
            let scale = 2f64.powf(peak.max(1024.).log2().ceil());
            for n in 0..=2 {
                self.fill(left, top + (base - top) * n / 2, right - left, 1, t.line);
            }
            for n in 0..=6 {
                self.fill(left + (right - left) * n / 6, top, 1, base - top, t.line);
            }
            if peak > 0. {
                text(
                    &rate(scale),
                    left,
                    right,
                    y + p(1),
                    top,
                    0,
                    t.muted,
                    DT_RIGHT,
                );
            }
            let mut line = Vec::with_capacity(history.points.len());
            for (j, label) in labels.iter().enumerate() {
                let color = if j == 0 { t.teal } else { t.blue };
                let row = cy - p(12) + j as i32 * p(24);
                self.fill(p(32), row + p(10), p(9), p(3), color);
                text(label, p(47), p(108), row, row + p(24), 0, t.muted, DT_LEFT);
                let value = latest[i].map_or_else(|| "—".into(), |v| rate(v[j]));
                text(
                    &value,
                    p(107),
                    left - p(14),
                    row,
                    row + p(24),
                    2,
                    color,
                    DT_RIGHT,
                );
                let Some((now, _)) = history.points.back() else {
                    continue;
                };
                let flush = |points: &mut Vec<POINT>| {
                    if let Some(end) = points.last() {
                        if points.len() > 1 {
                            stroke(dc, color, p(2), points);
                        }
                        rounded(
                            dc,
                            rect(end.x - p(2), end.y - p(2), end.x + p(3), end.y + p(3)),
                            p(5),
                            color,
                            color,
                        );
                        points.clear();
                    }
                };
                for &(at, rates) in &history.points {
                    if let Some(pair) = rates[i] {
                        let age = now.saturating_duration_since(at).as_secs_f64();
                        line.push(POINT {
                            x: right - ((right - left) as f64 * age / 60.).round() as i32,
                            y: base - ((base - top) as f64 * pair[j] / scale).round() as i32,
                        });
                    } else {
                        flush(&mut line);
                    }
                }
                flush(&mut line);
            }
        }
        let count = history.links();
        let suffix = if count == 1 { "adapter" } else { "adapters" };
        text(
            &format!("All disks   ·   {count} hardware {suffix}"),
            p(19),
            w - p(104),
            h - p(34),
            h,
            0,
            t.muted,
            DT_LEFT,
        );
        text(
            "Last 60 s",
            w - p(103),
            w - p(19),
            h - p(34),
            h,
            0,
            t.muted,
            DT_RIGHT,
        );
    }
}
#[test]
fn displays_binary_rates() {
    assert_eq!(rate(0.), "0 B/s");
    assert_eq!(rate(1536.), "1.5 KiB/s");
    assert_eq!(rate(2097152.), "2.0 MiB/s");
}
