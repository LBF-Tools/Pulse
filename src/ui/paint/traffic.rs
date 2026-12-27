use super::*;
use crate::watch::traffic::History;

fn rate(bytes: f64) -> String {
    amount(bytes, "/s")
}

fn amount(mut value: f64, suffix: &str) -> String {
    for unit in ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if value < 1024. || unit == "EiB" {
            return if unit == "B" || value >= 100. {
                format!("{value:.0} {unit}{suffix}")
            } else {
                format!("{value:.1} {unit}{suffix}")
            };
        }
        value /= 1024.;
    }
    unreachable!()
}

struct Tile {
    y: i32,
    bottom: i32,
    plot: RECT,
    row: i32,
    stride: i32,
    details: bool,
    totals: bool,
}
impl App {
    fn traffic_tile(&self, i: usize) -> Tile {
        let p = |v| self.px(v);
        let step = (self.height - p(126)) / 2;
        let y = p(95) + step * i as i32;
        let bottom = y + step - p(7);
        let details = bottom - y >= p(137);
        let totals = bottom - y >= p(187);
        let stride = p(if totals {
            73
        } else if details {
            51
        } else {
            24
        });
        let row = (y + bottom) / 2 - stride + p(12);
        let plot = rect(
            p(218),
            y + p(25),
            self.page_width() - p(32),
            bottom - p(if details { 30 } else { 12 }),
        );
        Tile {
            y,
            bottom,
            plot,
            row,
            stride,
            details,
            totals,
        }
    }

    pub(in crate::ui) fn traffic_marker(&self, pt: POINT) -> Option<Option<Instant>> {
        let history = self.system_history()?.traffic.as_ref()?;
        let p = |v| self.px(v);
        let w = self.page_width();
        if history.marker.is_some()
            && (w - p(133)..w - p(67)).contains(&pt.x)
            && (p(5)..p(43)).contains(&pt.y)
        {
            return Some(None);
        }
        for i in 0..2 {
            let tile = self.traffic_tile(i);
            let r = tile.plot;
            if (r.left..=r.right).contains(&pt.x)
                && (r.top..=r.bottom).contains(&pt.y)
                && r.right > r.left
            {
                return history
                    .near((pt.x - r.left) as f64 / (r.right - r.left) as f64, i)
                    .map(Some);
            }
            if (p(28)..r.left - p(8)).contains(&pt.x)
                && (tile.row..tile.row + 2 * tile.stride).contains(&pt.y)
            {
                let j = ((pt.y - tile.row) / tile.stride) as usize;
                if pt.y - tile.row - j as i32 * tile.stride < p(if tile.details { 46 } else { 24 })
                {
                    return history.peak(i, j).map(|p| Some(p.0));
                }
            }
        }
        None
    }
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
        let selected = history.selected();
        let live = selected.iter().any(Option::is_some);
        let span = history.span();
        if let Some(at) = history.marker {
            text(
                &format!("At  {}", crate::timing::sample_time(at)),
                p(126),
                w - p(148),
                p(8),
                p(40),
                2,
                t.text,
                DT_RIGHT,
            );
            text(
                "Live  ›",
                w - p(137),
                w - p(72),
                p(8),
                p(40),
                2,
                t.teal,
                DT_RIGHT,
            );
        } else {
            let status = if live {
                "Live   ·   1 s"
            } else if history.points.len() < 2 {
                "Measuring…"
            } else {
                "No rates   ·   Retry F5"
            };
            if live && !a.traffic_tile(0).details {
                text(
                    "Click a rate for peak",
                    p(131),
                    w - p(170),
                    p(8),
                    p(40),
                    0,
                    t.muted,
                    DT_CENTER,
                );
            }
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
        }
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
        let mut line = Vec::with_capacity(history.points.len());
        for (i, (name, labels)) in [
            ("Disk", ["Read", "Write"]),
            ("Network", ["Receive", "Send"]),
        ]
        .into_iter()
        .enumerate()
        {
            let tile = a.traffic_tile(i);
            let (y, bottom) = (tile.y, tile.bottom);
            let RECT {
                left,
                right,
                top,
                bottom: base,
            } = tile.plot;
            rounded(
                dc,
                rect(p(18), y, w - p(18), bottom),
                p(14),
                t.panel,
                t.line,
            );
            let title = if available[i] || history.points.is_empty() || selected[i].is_some() {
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
                tile.row - p(24),
                tile.row,
                2,
                t.text,
                DT_LEFT,
            );
            let peaks = [history.peak(i, 0), history.peak(i, 1)];
            let peak = peaks.iter().flatten().map(|p| p.1).fold(0., f64::max);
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
            if tile.details {
                let half = (left + right) / 2;
                text(
                    &format!("{span:.0} s ago"),
                    left,
                    half,
                    base + p(4),
                    bottom,
                    0,
                    t.muted,
                    DT_LEFT,
                );
                text(
                    "Now",
                    half,
                    right,
                    base + p(4),
                    bottom,
                    0,
                    t.muted,
                    DT_RIGHT,
                );
            }
            let xpos = |at| {
                let age = history
                    .points
                    .back()
                    .map_or(0., |p| p.0.saturating_duration_since(at).as_secs_f64());
                right - ((right - left) as f64 * age / span).round() as i32
            };
            let ypos = |value: f64| base - ((base - top) as f64 * value / scale).round() as i32;
            if let Some(at) = history.marker {
                self.fill(xpos(at), top, 1, base - top, t.text);
            }
            for (j, label) in labels.iter().enumerate() {
                let color = if j == 0 { t.teal } else { t.blue };
                let row = tile.row + j as i32 * tile.stride;
                self.fill(p(32), row + p(10), p(9), p(3), color);
                text(label, p(47), p(108), row, row + p(24), 0, t.muted, DT_LEFT);
                let value = selected[i].map_or_else(|| "—".into(), |v| rate(v[j]));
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
                if tile.details {
                    let high = peaks[j].map_or_else(|| "—".into(), |(_, value)| rate(value));
                    text(
                        if peaks[j].is_some() {
                            "Peak  ›"
                        } else {
                            "Peak"
                        },
                        p(47),
                        p(107),
                        row + p(23),
                        row + p(44),
                        0,
                        if peaks[j].is_some() { color } else { t.muted },
                        DT_LEFT,
                    );
                    text(
                        &high,
                        p(107),
                        left - p(14),
                        row + p(23),
                        row + p(44),
                        0,
                        t.muted,
                        DT_RIGHT,
                    );
                }
                if tile.totals {
                    let total =
                        history.observed[i].map_or_else(|| "—".into(), |v| amount(v[j] as f64, ""));
                    text(
                        "Observed",
                        p(47),
                        p(121),
                        row + p(44),
                        row + p(65),
                        0,
                        t.muted,
                        DT_LEFT,
                    );
                    text(
                        &total,
                        p(121),
                        left - p(14),
                        row + p(44),
                        row + p(65),
                        0,
                        t.muted,
                        DT_RIGHT,
                    );
                }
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
                        line.push(POINT {
                            x: xpos(at),
                            y: ypos(pair[j]),
                        });
                    } else {
                        flush(&mut line);
                    }
                }
                flush(&mut line);
            }
            if let (Some(at), Some(pair)) = (history.marker, selected[i]) {
                let x = xpos(at);
                for (value, color) in pair.into_iter().zip([t.teal, t.blue]) {
                    let y = ypos(value);
                    let d = p(5);
                    rounded(
                        dc,
                        rect(x - d, y - d, x + d + 1, y + d + 1),
                        2 * d,
                        color,
                        t.panel,
                    );
                }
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
        let footer = if a.traffic_tile(0).details && w >= p(530) {
            if history.marker.is_some() {
                "↑ ↓  Step    ·    End  Live".into()
            } else {
                "Click a chart to inspect".into()
            }
        } else {
            format!("Last {span:.0} s")
        };
        text(
            &footer,
            if w >= p(530) { w - p(209) } else { w - p(175) },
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
