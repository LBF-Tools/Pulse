use super::*;
use crate::watch::cpus::History;

// Prefer wide charts and complete rows, while adapting to the window's aspect ratio.
fn columns(count: usize, width: i32, height: i32) -> usize {
    let cost = |cols: usize| {
        let rows = count.div_ceil(cols);
        let aspect = width as f64 * rows as f64 / (height.max(1) as f64 * cols as f64);
        (aspect / 1.65).ln().abs() + 4.0 * (cols * rows - count) as f64 / count as f64
    };
    (1..=count)
        .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
        .unwrap_or(1)
}

pub(super) fn uptime(ticks: u64) -> String {
    let seconds = ticks / 1000;
    let days = seconds / 86400;
    let time = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    );
    if days == 0 {
        format!("Up {time}")
    } else {
        format!("Up {days}d {time}")
    }
}

impl App {
    fn processor_segment(&self, cores: bool) -> RECT {
        let p = |v| self.px(v);
        let (x, right) = if cores { (146, 244) } else { (18, 146) };
        rect(p(x), p(57), p(right), p(89))
    }
    pub(in crate::ui) fn processor_switch(&self, pt: POINT) -> bool {
        let Some(charts) = self.system_history().and_then(|s| s.processors.as_ref()) else {
            return false;
        };
        let r = self.processor_segment(!charts.physical());
        charts.can_group() && (r.left..r.right).contains(&pt.x) && (r.top..r.bottom).contains(&pt.y)
    }
    fn tiles(&self, count: usize) -> impl Iterator<Item = RECT> {
        let gap = self.px(4);
        let width = self.page_width() - self.px(36) + gap;
        let height = self.height - self.px(140) + gap;
        let cols = columns(count, width, height);
        let rows = count.div_ceil(cols);
        let (left, top) = (self.px(18), self.px(97));
        (0..count).map(move |i| {
            let col = i % cols;
            let row = i / cols;
            let x = |n: usize| left + width * n as i32 / cols as i32;
            let y = |n: usize| top + height * n as i32 / rows as i32;
            rect(x(col), y(row), x(col + 1) - gap, y(row + 1) - gap)
        })
    }

    pub(in crate::ui) fn processor_at(&self, pt: POINT) -> Option<usize> {
        let charts = self.system_history()?.processors.as_ref()?;
        let count = charts.count();
        self.tiles(count)
            .position(|r| (r.left..r.right).contains(&pt.x) && (r.top..r.bottom).contains(&pt.y))
    }
}

impl Canvas<'_> {
    pub(super) unsafe fn processor_header(&self, g: &History) {
        let a = self.a;
        let (w, t, dc) = (a.page_width(), a.theme, self.dc);
        let p = |v| a.px(v);
        let Some(map) = g.topology.as_ref().filter(|_| g.can_group()) else {
            draw(
                dc,
                "Logical processors",
                rect(p(19), p(53), w - p(165), p(94)),
                a.fonts[1],
                t.text,
                DT_LEFT,
            );
            return;
        };
        let panel = rect(p(18), p(57), p(244), p(89));
        rounded(dc, panel, p(12), t.panel, t.line);
        for physical in [false, true] {
            let mut r = a.processor_segment(physical);
            let active = physical == g.physical();
            if active {
                InflateRect(&mut r, -p(2), -p(2));
                rounded(dc, r, p(10), t.selected, t.selected);
            }
            let label = if physical {
                format!(
                    "{} core{}",
                    map.cores.len(),
                    if map.cores.len() == 1 { "" } else { "s" }
                )
            } else {
                format!(
                    "{} logical CPU{}",
                    map.logical,
                    if map.logical == 1 { "" } else { "s" }
                )
            };
            draw(
                dc,
                &label,
                r,
                a.fonts[2],
                if active { t.teal } else { t.muted },
                DT_CENTER,
            );
        }
        if w >= p(580) {
            draw(
                dc,
                &map.description,
                rect(p(258), p(53), w - p(118), p(94)),
                a.fonts[0],
                t.muted,
                DT_LEFT,
            );
        }
    }

    pub(super) unsafe fn processor_grid(
        &self,
        graphs: &History,
        kernel: bool,
        latest: Option<crate::collect::SystemSample>,
    ) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let Some((now, loads)) = graphs.frames.back() else {
            let msg = match latest {
                None => "Reading processor counters…",
                Some(s) if s.cores > 64 => "Charts support up to 64 logical processors.",
                _ => "Waiting for processor counters…",
            };
            draw(
                dc,
                msg,
                rect(p(14), p(96), w - p(14), h - p(20)),
                a.fonts[0],
                t.muted,
                DT_CENTER,
            );
            return;
        };
        let span = now
            .saturating_duration_since(graphs.frames[0].0)
            .as_secs_f64()
            .clamp(5., 60.);
        let count = graphs.count();
        let selection = graphs.selected_tile();
        let peak = (0..count)
            .filter_map(|i| graphs.load(i, loads).map(|v| (i, v.busy)))
            .reduce(|a, b| if a.1 >= b.1 { a } else { b });
        let mut points = Vec::with_capacity(graphs.frames.len() + 2);
        let mut value = String::with_capacity(12);
        for (i, tile) in a.tiles(count).enumerate() {
            let load = graphs.load(i, loads);
            let (l, r, u, b) = (tile.left, tile.right, tile.top, tile.bottom);
            let hot = peak.is_some_and(|(index, busy)| index == i && busy > 0.);
            let border = match selection {
                Some(index) if index == i => t.blue,
                None if hot => t.teal,
                _ => t.line,
            };
            rounded(dc, rect(l, u, r, b), p(8), t.panel, border);
            let tall = b - u >= p(37);
            let wide = r - l >= p(77);
            let top = if tall { u + p(21) } else { u + p(3) };
            let base = b - p(4);
            let left = l + p(4);
            let right = r - p(4);
            if top >= base || right <= left {
                continue;
            }
            if tall {
                use std::fmt::Write;
                value.clear();
                if wide {
                    let _ = write!(value, "{i}");
                } else if let Some(v) = load {
                    let _ = write!(value, "{:.0}%", v.busy);
                } else {
                    value.push('—');
                }
                draw(
                    dc,
                    &value,
                    rect(l + p(6), u + p(1), r - p(6), top),
                    a.fonts[2],
                    if wide { t.muted } else { t.text },
                    DT_LEFT,
                );
                if wide {
                    value.clear();
                    if let Some(v) = load {
                        let _ = write!(value, "{:.0}%", v.busy);
                    } else {
                        value.push('—');
                    }
                    draw(
                        dc,
                        &value,
                        rect(l + p(25), u + p(1), r - p(6), top),
                        a.fonts[2],
                        t.text,
                        DT_RIGHT,
                    );
                }
            }
            if base - top >= p(40) {
                self.fill(left, (top + base) / 2, right - left, 1, t.line);
            }
            for overlay in [false, true] {
                if overlay && !kernel {
                    break;
                }
                let color = if overlay { t.amber } else { t.teal };
                let flush = |points: &mut Vec<POINT>| {
                    let n = points.len();
                    if n == 0 {
                        return;
                    }
                    let end = points[n - 1];
                    if n > 1 {
                        if !overlay && !t.contrast {
                            points.push(POINT { x: end.x, y: base });
                            points.push(POINT {
                                x: points[0].x,
                                y: base,
                            });
                            SelectObject(dc, GetStockObject(NULL_PEN));
                            SelectObject(dc, GetStockObject(DC_BRUSH));
                            SetDCBrushColor(dc, mix(t.panel, color, 22));
                            Polygon(dc, points.as_ptr(), points.len() as i32);
                        }
                        SelectObject(dc, GetStockObject(DC_PEN));
                        SetDCPenColor(dc, color);
                        Polyline(dc, points.as_ptr(), n as i32);
                    }
                    fill(dc, rect(end.x - 1, end.y - 1, end.x + 1, end.y + 1), color);
                    points.clear();
                };
                for (at, values) in &graphs.frames {
                    let Some(v) = graphs.load(i, values) else {
                        flush(&mut points);
                        continue;
                    };
                    let age = now.saturating_duration_since(*at).as_secs_f64();
                    let percent = if overlay { v.kernel } else { v.busy };
                    points.push(POINT {
                        x: right - (age * (right - left) as f64 / span).round() as i32,
                        y: base - (percent * (base - top) as f32 / 100.).round() as i32,
                    });
                }
                flush(&mut points);
            }
        }
        let footer = |s: &str, x: i32, end: i32, color, align| {
            draw(
                dc,
                s,
                rect(x, h - p(38), end, h - p(6)),
                a.fonts[2],
                color,
                align,
            )
        };
        let unit = if graphs.physical() { "Core" } else { "CPU" };
        if let Some(i) = selection {
            let load = graphs.load(i, loads);
            let total =
                load.map_or_else(|| "Total  —".into(), |v| format!("Total  {:.1}%", v.busy));
            footer(&total, p(19), p(118), t.teal, DT_LEFT);
            if kernel {
                let active = load.map_or_else(
                    || "Kernel  —".into(),
                    |v| format!("Kernel  {:.1}%", v.kernel),
                );
                footer(&active, p(122), p(233), t.amber, DT_LEFT);
            }
            let x = if kernel { 238 } else { 122 };
            footer(&format!("{span:.0} s"), p(x), p(x + 40), t.muted, DT_LEFT);
            let mut s = format!("{unit} {i}");
            if let Some(map) = graphs.topology.as_ref().filter(|_| graphs.can_group()) {
                if graphs.physical() {
                    let members = map.members(i);
                    let label = if members.contains(',') { "CPUs" } else { "CPU" };
                    s.push_str(&format!("  ·  {label} {members}"));
                } else if let Some(core) = map.core_for(i) {
                    s.push_str(&format!("  ·  Core {core}"));
                }
            }
            footer(&s, p(x + 43), w - p(19), t.blue, DT_RIGHT);
        } else {
            footer("Total", p(19), p(59), t.teal, DT_LEFT);
            if kernel {
                footer("Kernel", p(66), p(116), t.amber, DT_LEFT);
            }
            footer(&format!("{span:.0} s"), p(125), p(165), t.muted, DT_LEFT);
            let status = match peak {
                Some((i, v)) if v > 0. => format!("Busiest   {unit} {i}   ·   {v:.1}%"),
                Some(_) => "All processors idle".into(),
                None => "Waiting for a second reading…".into(),
            };
            footer(&status, p(165), w - p(19), t.text, DT_RIGHT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uptime_counts_full_days() {
        assert_eq!(uptime(999), "Up 00:00:00");
        assert_eq!(uptime(90_061_400), "Up 1d 01:01:01");
        assert_eq!(uptime(8_640_000_000), "Up 100d 00:00:00");
    }
    #[test]
    fn grid_fits_the_minimum_monitor() {
        for n in 1..=64 {
            let cols = columns(n, 437, 165);
            assert!(437 / cols >= 38);
            assert!(165 / n.div_ceil(cols) >= 16);
        }
    }
}
