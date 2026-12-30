use super::*;
use crate::watch::cpus::History;
mod detail;
mod traces;

// The grid uses one font and at most three digits plus a percent sign.
// Draw both columns as batches, retaining native font metrics and clipping.
unsafe fn tile_labels(
    dc: HDC,
    font: HFONT,
    labels: &[(RECT, Option<u32>, bool)],
    t: theme::Palette,
    right: bool,
) {
    if labels.is_empty() {
        return;
    }
    SelectObject(dc, font);
    let mut metrics = TEXTMETRICW::default();
    if GetTextMetricsW(dc, &mut metrics) == 0 {
        return;
    }
    let old = SetTextAlign(dc, if right { TA_RIGHT } else { TA_LEFT });
    for &(r, number, percent) in labels {
        let mut text = [0u16; 4];
        let mut start = text.len();
        if let Some(mut n) = number {
            if percent {
                start -= 1;
                text[start] = b'%' as u16;
            }
            loop {
                start -= 1;
                text[start] = b'0' as u16 + (n % 10) as u16;
                n /= 10;
                if n == 0 {
                    break;
                }
            }
        } else {
            start -= 1;
            text[start] = '—' as u16;
        }
        SetTextColor(dc, if percent { t.text } else { t.muted });
        ExtTextOutW(
            dc,
            if right { r.right } else { r.left },
            r.top + (r.bottom - r.top - metrics.tmHeight) / 2,
            ETO_CLIPPED,
            &r,
            text[start..].as_ptr(),
            (text.len() - start) as u32,
            null(),
        );
    }
    SetTextAlign(dc, old);
}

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
        if charts.expanded {
            return None;
        }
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
                if active {
                    t.selection_ink(true, t.teal)
                } else {
                    t.muted
                },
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
        let span = graphs.span();
        let count = graphs.count();
        let selection = graphs.selected_tile();
        if let Some(i) = selection.filter(|_| graphs.expanded) {
            self.processor_detail(graphs, i, kernel, *now, span);
            return;
        }
        let peak = graphs.busiest();
        let mut traces = traces::Traces::new(count, graphs.frames.len(), kernel, !t.contrast);
        let mut left_labels = Vec::with_capacity(count);
        let mut right_labels = Vec::with_capacity(count);
        let ages: Vec<_> = graphs
            .frames
            .iter()
            .map(|(at, _)| now.saturating_duration_since(*at).as_secs_f64() / span)
            .collect();
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SelectObject(dc, GetStockObject(DC_PEN));
        SetDCBrushColor(dc, t.panel);
        for (i, tile) in a.tiles(count).enumerate() {
            let load = graphs.load(i, loads);
            let (l, r, u, b) = (tile.left, tile.right, tile.top, tile.bottom);
            let hot = peak.is_some_and(|(index, busy)| index == i && busy > 0.);
            let border = match selection {
                Some(index) if index == i => t.blue,
                None if hot => t.teal,
                _ => t.line,
            };
            SetDCPenColor(dc, border);
            RoundRect(dc, l, u, r, b, p(8), p(8));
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
                let percent = load.map(|v| v.busy.round_ties_even().clamp(0., 100.) as u32);
                left_labels.push((
                    rect(l + p(6), u + p(1), r - p(6), top),
                    if wide { Some(i as u32) } else { percent },
                    !wide,
                ));
                if wide {
                    right_labels.push((rect(l + p(25), u + p(1), r - p(6), top), percent, true));
                }
            }
            if base - top >= p(40) {
                let mid = (top + base) / 2;
                row_fill(dc, rect(left, mid, right, mid + 1), t.line);
            }
            let y = |v: f32| base - (v * (base - top) as f32 / 100.).round() as i32;
            for ((_, values), age) in graphs.frames.iter().zip(&ages) {
                if let Some(v) = graphs.load(i, values) {
                    let x = right - (age * (right - left) as f64).round() as i32;
                    traces.point(x, y(v.busy), kernel.then(|| y(v.kernel)));
                } else {
                    traces.finish(base, !t.contrast);
                }
            }
            traces.finish(base, !t.contrast);
        }
        traces.draw(dc, t);
        tile_labels(dc, a.fonts[2], &left_labels, t, false);
        tile_labels(dc, a.fonts[2], &right_labels, t, true);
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
            let s = graphs.description(i);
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
