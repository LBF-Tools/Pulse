use super::*;
use crate::watch::traffic::{DiskMetric, History};

fn active_time(value: f64) -> String {
    if value == 0. || value == 100. {
        format!("{value:.0}%")
    } else if value < 0.1 {
        "<0.1%".into()
    } else if value > 99.9 {
        ">99.9%".into()
    } else {
        format!("{value:.1}%")
    }
}

fn latency(ms: f64) -> String {
    if ms == 0. {
        "0 ms".into()
    } else if ms < 0.01 {
        "<0.01 ms".into()
    } else if ms < 10. {
        format!("{ms:.2} ms")
    } else if ms < 1000. {
        format!("{ms:.1} ms")
    } else {
        format!("{:.2} s", ms / 1000.)
    }
}

fn operations(mut value: f64, rate: bool) -> String {
    let suffix = if rate { "IOPS" } else { "ops" };
    for prefix in ["", "k", "M", "G", "T", "P", "E"] {
        if value < 1000. || prefix == "E" {
            return if value >= 100. || value.fract() < 0.05 {
                format!("{value:.0} {prefix}{suffix}")
            } else {
                format!("{value:.1} {prefix}{suffix}")
            };
        }
        value /= 1000.;
    }
    unreachable!()
}

fn rate(bytes: f64) -> String {
    amount(bytes, "/s")
}

fn bit_rate(mut bits: f64) -> String {
    for unit in ["bps", "Kbps", "Mbps", "Gbps", "Tbps", "Pbps", "Ebps"] {
        if bits < 1000. || unit == "Ebps" {
            return if bits >= 100. || bits.fract() < 0.05 || unit == "bps" {
                format!("{bits:.0} {unit}")
            } else {
                format!("{bits:.1} {unit}")
            };
        }
        bits /= 1000.;
    }
    unreachable!()
}

// Keep geometry in bytes/s, even for decimal network scales.
fn bit_scale(peak: f64) -> f64 {
    decimal_scale(peak * 8., 1000.) / 8.
}
fn decimal_scale(bps: f64, mut unit: f64) -> f64 {
    while bps > unit * 5. {
        unit *= 10.;
    }
    if bps <= unit {
        unit
    } else if bps <= 2. * unit {
        unit * 2.
    } else {
        unit * 5.
    }
}

unsafe fn chart_grid(dc: HDC, r: RECT, color: u32) {
    let mut points = [POINT::default(); 20];
    for (n, pair) in points.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        if n < 3 {
            let y = r.top + (r.bottom - r.top) * n as i32 / 2;
            pair[0] = POINT { x: r.left, y };
            pair[1] = POINT { x: r.right, y };
        } else {
            let x = r.left + (r.right - r.left) * (n as i32 - 3) / 6;
            pair[0] = POINT { x, y: r.top };
            pair[1] = POINT { x, y: r.bottom };
        }
    }
    SelectObject(dc, GetStockObject(DC_PEN));
    SetDCPenColor(dc, color);
    PolyPolyline(dc, points.as_ptr(), [2u32; 10].as_ptr(), 10);
}

fn link_speed([down, up]: [u64; 2]) -> String {
    let speed = |v| {
        if matches!(v, 0 | u64::MAX) {
            "—".into()
        } else {
            bit_rate(v as f64)
        }
    };
    if down == up {
        format!("Link  {}", speed(down))
    } else {
        format!("↓ {}   ↑ {}", speed(down), speed(up))
    }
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
    rows: i32,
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
        let single = i == 0
            && self
                .system_history()
                .and_then(|s| s.traffic.as_ref())
                .is_some_and(|h| h.metric == DiskMetric::Activity && h.devices(0).len() < 2);
        let rows = if single { 1 } else { 2 };
        let row = (y + bottom - stride * rows) / 2 + p(12);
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
            rows,
            details,
            totals,
        }
    }

    fn device_rect(&self, group: usize) -> RECT {
        let tile = self.traffic_tile(group);
        rect(
            tile.plot.left,
            tile.y,
            tile.plot.right - self.px(96),
            tile.plot.top,
        )
    }
    pub(in crate::ui) fn device_anchor(&self, group: usize) -> POINT {
        let r = self.device_rect(group);
        POINT {
            x: r.left + self.nav_width(),
            y: r.bottom,
        }
    }
    pub(in crate::ui) fn traffic_device_at(&self, pt: POINT, header: bool) -> Option<usize> {
        self.system_history()?.traffic.as_ref()?;
        (0..2).find(|&group| {
            let r = if header {
                self.device_rect(group)
            } else {
                let tile = self.traffic_tile(group);
                rect(
                    self.px(18),
                    tile.y,
                    self.page_width() - self.px(18),
                    tile.bottom,
                )
            };
            (r.left..r.right).contains(&pt.x) && (r.top..r.bottom).contains(&pt.y)
        })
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
                && (tile.row..tile.row + tile.rows * tile.stride).contains(&pt.y)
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
        let live = selected.iter().flatten().any(Option::is_some)
            || (history.metric == DiskMetric::Response
                && available[0]
                && history.has_metric(history.metric)
                && history.points.len() >= 2);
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
                    "Click a value for peak",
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
            let bits = i == 1 && history.bits;
            let iops = i == 0 && history.metric == DiskMetric::Operations;
            let response = i == 0 && history.metric == DiskMetric::Response;
            let activity = i == 0 && history.metric == DiskMetric::Activity;
            let labels = if activity {
                [
                    if history.device(0).is_none() && tile.rows == 2 {
                        "Busiest"
                    } else {
                        "Active"
                    },
                    "All avg",
                ]
            } else {
                labels
            };
            let display = |bytes: f64| {
                if activity {
                    active_time(bytes)
                } else if response {
                    latency(bytes)
                } else if iops {
                    operations(bytes, true)
                } else if bits {
                    bit_rate(bytes * 8.)
                } else {
                    rate(bytes)
                }
            };
            {
                let r = a.device_rect(i);
                let caption = history
                    .device(i)
                    .map_or(if i == 0 { "All disks" } else { "All adapters" }, |dev| {
                        dev.name.as_str()
                    });
                let color = if history.device(i).is_some_and(|dev| !dev.active) {
                    t.amber
                } else {
                    t.teal
                };
                let x = r.left + p(5);
                let cy = (r.top + r.bottom) / 2;
                stroke(
                    dc,
                    color,
                    p(2),
                    &[
                        POINT {
                            x: x - p(4),
                            y: cy - p(2),
                        },
                        POINT { x, y: cy + p(2) },
                        POINT {
                            x: x + p(4),
                            y: cy - p(2),
                        },
                    ],
                );
                text(
                    caption,
                    r.left + p(18),
                    r.right,
                    r.top,
                    r.bottom,
                    2,
                    color,
                    DT_LEFT,
                );
            }
            let title = if activity
                && !history.points.is_empty()
                && !history.has_metric(history.metric)
            {
                "Activity unavailable"
            } else if response && !history.points.is_empty() && !history.has_metric(history.metric)
            {
                "Timing unavailable"
            } else if iops && !history.points.is_empty() && !history.has_metric(history.metric) {
                "IOPS unavailable"
            } else if available[i]
                || history.points.is_empty()
                || selected[i].iter().any(Option::is_some)
            {
                if activity {
                    "Disk active time"
                } else if response {
                    "Response time"
                } else if iops {
                    "Disk operations"
                } else {
                    name
                }
            } else if i == 0 {
                "Disk unavailable"
            } else if history.device(1).is_some() {
                "Network offline"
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
            let scale = if activity {
                100.
            } else if response {
                decimal_scale(peak, 0.1)
            } else if iops {
                decimal_scale(peak, 1.)
            } else if bits {
                bit_scale(peak)
            } else {
                2f64.powf(peak.max(1024.).log2().ceil())
            };
            chart_grid(dc, tile.plot, t.line);
            if activity || peak > 0. {
                text(
                    &display(scale),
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
            for (j, label) in labels.iter().take(tile.rows as usize).enumerate() {
                let color = if j == 0 { t.teal } else { t.blue };
                let row = tile.row + j as i32 * tile.stride;
                self.fill(p(32), row + p(10), p(9), p(3), color);
                text(label, p(47), p(108), row, row + p(24), 0, t.muted, DT_LEFT);
                let value = selected[i][j].map_or_else(|| "—".into(), display);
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
                    let high = peaks[j].map_or_else(|| "—".into(), |(_, value)| display(value));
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
                    let total = if activity {
                        peaks[j]
                            .map_or_else(|| "—".into(), |(at, _)| crate::timing::sample_time(at))
                    } else if response {
                        history.response_mean()[j].map_or_else(|| "—".into(), latency)
                    } else {
                        history.observed[i].map_or_else(
                            || "—".into(),
                            |v| {
                                if iops {
                                    operations(v[j] as f64, false)
                                } else {
                                    amount(v[j] as f64, "")
                                }
                            },
                        )
                    };
                    text(
                        if activity {
                            "Peak at"
                        } else if response {
                            "Mean"
                        } else {
                            "Observed"
                        },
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
                    if let Some(value) = rates[i][j] {
                        line.push(POINT {
                            x: xpos(at),
                            y: ypos(value),
                        });
                    } else {
                        flush(&mut line);
                    }
                }
                flush(&mut line);
            }
            if let Some(at) = history.marker {
                let x = xpos(at);
                for (value, color) in selected[i].into_iter().zip([t.teal, t.blue]) {
                    let Some(value) = value else { continue };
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
        let busiest = history.busiest().map(|name| format!("Busiest  {name}"));
        let disk = busiest
            .as_deref()
            .unwrap_or_else(|| history.device(0).map_or("All disks", |d| d.name.as_str()));
        let scope = if let Some(dev) = history.device(1) {
            let status = if dev.active {
                link_speed(dev.speed)
            } else {
                "Offline".into()
            };
            format!("{disk}   ·   {status}")
        } else {
            format!("{disk}   ·   {count} hardware {suffix}")
        };
        let full_hint = a.traffic_tile(0).details && w >= p(530);
        let edge = if full_hint { w - p(209) } else { w - p(100) };
        text(&scope, p(19), edge, h - p(34), h, 0, t.muted, DT_LEFT);
        let footer = if full_hint {
            if history.marker.is_some() {
                "↑ ↓  Step    ·    End  Live".into()
            } else {
                "Click a chart to inspect".into()
            }
        } else {
            format!("Last {span:.0} s")
        };
        text(&footer, edge, w - p(19), h - p(34), h, 0, t.muted, DT_RIGHT);
    }
}
#[test]
fn active_time_preserves_the_scale_endpoints() {
    assert_eq!(active_time(0.), "0%");
    assert_eq!(active_time(0.01), "<0.1%");
    assert_eq!(active_time(23.66), "23.7%");
    assert_eq!(active_time(99.98), ">99.9%");
    assert_eq!(active_time(100.), "100%");
}
#[test]
fn response_units_keep_fast_and_slow_io_distinct() {
    assert_eq!(latency(0.), "0 ms");
    assert_eq!(latency(0.001), "<0.01 ms");
    assert_eq!(latency(0.32), "0.32 ms");
    assert_eq!(latency(17.68), "17.7 ms");
    assert_eq!(latency(1250.), "1.25 s");
    assert_eq!(decimal_scale(0.33, 0.1), 0.5);
}
#[test]
fn decimal_scale_encloses_the_peak() {
    assert_eq!(operations(0., true), "0 IOPS");
    assert_eq!(operations(1250., true), "1.2 kIOPS");
    assert_eq!(operations(4_000., false), "4 kops");
    for (bps, limit) in [
        (0., 1000.),
        (1001., 2000.),
        (2000., 2000.),
        (2100., 5000.),
        (5001., 10000.),
        (45_200_000., 50_000_000.),
    ] {
        assert_eq!(bit_scale(bps / 8.) * 8., limit);
    }
}
#[test]
fn displays_binary_rates() {
    assert_eq!(bit_rate(125_000.0 * 8.), "1 Mbps");
    assert_eq!(link_speed([2_500_000_000; 2]), "Link  2.5 Gbps");
    assert_eq!(link_speed([u64::MAX, 100_000_000]), "↓ —   ↑ 100 Mbps");
    assert_eq!(rate(0.), "0 B/s");
    assert_eq!(rate(1536.), "1.5 KiB/s");
    assert_eq!(rate(2097152.), "2.0 MiB/s");
}
