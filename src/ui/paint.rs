use super::*;
mod app_history_view;
mod catalog;
mod family_view;
mod files;
mod memory;
mod network;
mod performance;
mod processors;
mod spikes;
#[cfg(test)]
mod tests;
mod thread_view;
mod traffic;
pub(super) mod watchlist;
mod window_list_view;
use windows_sys::Win32::UI::Shell::DefSubclassProc;
// Keep at most one small drawing surface per process window. Only the
// allocation survives a frame. Every invalidated pixel is painted anew.
pub(super) struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    width: i32,
    height: i32,
}

impl Surface {
    unsafe fn new(screen: HDC, width: i32, height: i32) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let dc = CreateCompatibleDC(screen);
        if dc.is_null() {
            return None;
        }
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        let surface = Self {
            dc,
            bitmap,
            width,
            height,
        };
        if bitmap.is_null() || SelectObject(dc, bitmap).is_null() {
            return None;
        }
        Some(surface)
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            // Destroy the DC before releasing the selected bitmap.
            DeleteDC(self.dc);
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap);
            }
        }
    }
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}
fn mix(a: u32, b: u32, percent: u32) -> u32 {
    let channel = |shift: u32| {
        (((a >> shift) & 255) * (100 - percent) + ((b >> shift) & 255) * percent) / 100
    };
    channel(0) | (channel(8) << 8) | (channel(16) << 16)
}
unsafe fn fill(dc: HDC, r: RECT, c: u32) {
    SetDCBrushColor(dc, c);
    FillRect(dc, &r, GetStockObject(DC_BRUSH));
}
pub(super) unsafe fn rounded(dc: HDC, r: RECT, radius: i32, base: u32, stroke: u32) {
    SelectObject(dc, GetStockObject(DC_BRUSH));
    SelectObject(dc, GetStockObject(DC_PEN));
    SetDCBrushColor(dc, base);
    SetDCPenColor(dc, stroke);
    RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
}
pub(super) unsafe fn draw(dc: HDC, s: &str, mut r: RECT, font: HFONT, c: u32, align: u32) {
    if r.right <= r.left {
        return;
    }
    SelectObject(dc, font);
    SetTextColor(dc, c);
    // UTF-8 byte length bounds the UTF-16 unit count. Keep the trailing
    // zero for DrawTextW and allocate only for long names and paths.
    let mut short = [0u16; 96];
    let long;
    let label = if s.len() < short.len() {
        for (slot, unit) in short.iter_mut().zip(s.encode_utf16()) {
            *slot = unit;
        }
        short.as_ptr()
    } else {
        long = wide(s);
        long.as_ptr()
    };
    DrawTextW(
        dc,
        label,
        -1,
        &mut r,
        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | align,
    );
}
// The table selects its font once per row. Only simple numeric cells
// bypass DrawText's layout. Keep native kerning for names and controls,
// and its ellipsis when a column is narrower than the reading.
unsafe fn number(dc: HDC, s: &str, r: RECT, font: HFONT, color: u32) {
    if r.right <= r.left {
        return;
    }
    let mut buf = [0u16; 32];
    if s.len() <= buf.len() && s.is_ascii() {
        for (slot, b) in buf.iter_mut().zip(s.bytes()) {
            *slot = u16::from(b);
        }
        let n = s.len() as i32;
        let mut size = SIZE::default();
        if GetTextExtentPoint32W(dc, buf.as_ptr(), n, &mut size) != 0 && size.cx <= r.right - r.left
        {
            SetTextColor(dc, color);
            let y = r.top + (r.bottom - r.top - size.cy) / 2;
            if ExtTextOutW(
                dc,
                r.right - size.cx,
                y,
                ETO_CLIPPED,
                &r,
                buf.as_ptr(),
                n as u32,
                null(),
            ) != 0
            {
                return;
            }
        }
    }
    draw(dc, s, r, font, color, DT_RIGHT);
}
// Resolve clipping before drawing. Interleaving visibility queries with
// GDI output can force a flush between adjacent cells. A clipped-out row
// needs no drawing at all, while a visible margin still needs its stripe.
unsafe fn visible_cells(
    dc: HDC,
    r: RECT,
    columns: &[RECT; columns::COUNT],
    layout: Columns,
) -> Option<u16> {
    let mut clip = RECT::default();
    let kind = GetClipBox(dc, &mut clip);
    if kind == NULLREGION || (kind != 0 && (clip.bottom <= r.top || clip.top >= r.bottom)) {
        return None;
    }
    let mut visible = 0u16;
    for col in layout.iter() {
        let b = &columns[col];
        if b.right <= b.left || (kind != 0 && (b.right <= clip.left || b.left >= clip.right)) {
            continue;
        }
        if kind == SIMPLEREGION || RectVisible(dc, &rect(b.left, r.top, b.right, r.bottom)) != 0 {
            visible |= 1 << col;
        }
    }
    Some(visible)
}
// A solid rectangle needs no text or brush. Keep the table's background
// fills in the same GDI batch as the text. Keep the fallback brush local.
unsafe fn row_fill(dc: HDC, area: RECT, color: u32) {
    SetBkColor(dc, color);
    if ExtTextOutW(dc, 0, 0, ETO_OPAQUE, &area, null(), 0, null()) == 0 {
        let prior = GetDCBrushColor(dc);
        fill(dc, area, color);
        SetDCBrushColor(dc, prior);
    }
}
unsafe fn stroke(dc: HDC, c: u32, width: i32, points: &[POINT]) {
    let pen = CreatePen(PS_SOLID, width, c);
    let old = SelectObject(dc, pen);
    Polyline(dc, points.as_ptr(), points.len() as i32);
    SelectObject(dc, old);
    DeleteObject(pen);
}
struct Canvas<'a> {
    a: &'a App,
    dc: HDC,
    compact: bool,
}
// A flat memory chart depends on both labels and the two ends of the line.
// Gaps and slopes always request a repaint. Use the same rounding as metric().
#[derive(PartialEq)]
pub(super) struct MemoryFrame {
    percent: String,
    free: String,
    length: i32,
    height: i32,
}

fn chart_height(percent: f64, pixels: i32) -> i32 {
    (percent.clamp(0., 100.) * pixels as f64 / 100.).round() as i32
}

fn chart_offset(age: f64, width: i32, span: f64) -> i32 {
    (age * width as f64 / span).round() as i32
}

impl App {
    fn free_memory(&self) -> Option<u64> {
        self.preview_free
            .or_else(|| self.view.snap.as_ref()?.ram.map(|m| m.0))
    }

    pub(super) fn memory_frame(&self) -> Option<MemoryFrame> {
        if self.history.len() < 2 || self.stale() || self.watch.is_some() || self.panel.is_some() {
            return None;
        }
        let &(now, _, Some(percent)) = self.history.last()? else {
            return None;
        };
        let pixels = self.px(34);
        let height = chart_height(percent, pixels);
        if !self
            .history
            .iter()
            .all(|p| p.2.is_some_and(|v| chart_height(v, pixels) == height))
        {
            return None;
        }
        let age = now
            .saturating_duration_since(self.history[0].0)
            .as_secs_f64();
        let width = self.card_width() - self.px(6) - self.px(144);
        Some(MemoryFrame {
            percent: format!("{percent:.1}%"),
            free: format!("{:.1} GiB free", self.free_memory()? as f64 / 1073741824.),
            length: chart_offset(age, width, age.clamp(5., 60.)),
            height,
        })
    }

    fn memory_left(&self) -> i32 {
        self.width - self.px(18) - self.card_width()
    }

    pub(super) fn metric_damage_end(&self, before: Option<MemoryFrame>) -> i32 {
        if before.is_some() && before == self.memory_frame() {
            self.memory_left()
        } else {
            self.width
        }
    }
}
impl Canvas<'_> {
    unsafe fn label(&self, s: &str, x: i32, y: i32, width: i32, font: usize, c: u32) {
        draw(
            self.dc,
            s,
            rect(x, self.a.px(y), x + width, self.a.px(y + 24)),
            self.a.fonts[font],
            c,
            DT_LEFT,
        );
    }
    unsafe fn fill(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        fill(self.dc, rect(x, y, x + w, y + h), c);
    }
    unsafe fn metric(&self, x: i32, width: i32, cpu: bool) {
        let a = self.a;
        let t = a.theme;
        let p = |v| a.px(v);
        let dc = self.dc;
        let c = if cpu { t.teal } else { t.blue };
        let surface = if t.contrast { t.bg } else { mix(t.panel, c, 5) };
        rounded(
            dc,
            rect(x, p(6), x + width + p(4), p(58)),
            p(16),
            surface,
            if t.contrast { t.edge } else { surface },
        );
        let left = x + p(144);
        let right = x + width - p(6);
        let x = x + p(10);
        let label = if cpu { "CPU" } else { "Memory" };
        let reading = a
            .history
            .last()
            .filter(|_| a.manual_table() || !a.stale())
            .and_then(|v| if cpu { v.1 } else { v.2 });
        let value = reading
            .map(|n| format!("{n:.1}%"))
            .unwrap_or_else(|| "—".into());
        self.label(label, x, 10, p(58), 2, t.text);
        draw(
            dc,
            &value,
            rect(x + p(55), p(10), left - p(12), p(34)),
            a.fonts[3],
            c,
            DT_RIGHT,
        );
        let base = p(49);
        self.fill(left, base, right - left, 1, t.line);
        if !cpu && (a.manual_table() || !a.stale()) {
            if let Some(free) = a.free_memory() {
                self.label(
                    &format!("{:.1} GiB free", free as f64 / 1073741824.),
                    x,
                    30,
                    p(118),
                    0,
                    t.muted,
                );
            }
        }
        let Some((now, _, _)) = a.history.last() else {
            return;
        };
        let span = now
            .saturating_duration_since(a.history[0].0)
            .as_secs_f64()
            .clamp(5., 60.);
        if cpu {
            if a.review.is_none() {
                self.label(
                    &format!("History · {span:.0} s  ›"),
                    x,
                    30,
                    p(126),
                    2,
                    t.teal,
                );
            } else {
                self.label(&format!("Last {span:.0} s"), x, 30, p(118), 0, t.muted);
            }
        }
        let mut points = Vec::with_capacity(a.history.len() + 2);
        let flush = |points: &mut Vec<POINT>| self.plot(points, base, c, surface);
        for &(at, load, ram) in &a.history {
            let Some(v) = (if cpu { load } else { ram }) else {
                flush(&mut points);
                continue;
            };
            let age = now.saturating_duration_since(at).as_secs_f64();
            points.push(POINT {
                x: right - chart_offset(age, right - left, span),
                y: base - chart_height(v, p(34)),
            });
        }
        flush(&mut points);
    }
    unsafe fn plot(&self, points: &mut Vec<POINT>, base: i32, c: u32, bg: u32) {
        let dc = self.dc;
        let t = self.a.theme;
        let p = |v| self.a.px(v);

        if points.is_empty() {
            return;
        }
        let n = points.len();
        let end = points[n - 1];
        if n > 1 {
            if !t.contrast {
                points.push(POINT { x: end.x, y: base });
                points.push(POINT {
                    x: points[0].x,
                    y: base,
                });
                SelectObject(dc, GetStockObject(NULL_PEN));
                SelectObject(dc, GetStockObject(DC_BRUSH));
                SetDCBrushColor(dc, mix(bg, c, 18));
                Polygon(dc, points.as_ptr(), points.len() as i32);
            }
            stroke(dc, c, p(2), &points[..n]);
        }
        rounded(
            dc,
            rect(end.x - p(3), end.y - p(3), end.x + p(4), end.y + p(4)),
            p(7),
            c,
            c,
        );
        points.clear();
    }
    unsafe fn monitor(&self, watch: &focus::Monitor, screen: HDC) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        let system = a.system_history();
        if let Some(history) = system.and_then(|s| s.memory.as_deref()) {
            self.memory_view(history);
            return;
        }
        if let Some(history) = system.and_then(|s| s.traffic.as_deref()) {
            self.traffic_view(history);
            return;
        }
        let grid = system.is_some_and(|s| s.processors.is_some());
        let (detail, ready) = match &watch.target {
            focus::Target::Group(rows) => return self.watchlist(rows, screen),
            focus::Target::Process { key, history } => {
                (format!("PID {}", key.pid), !history.points.is_empty())
            }
            focus::Target::System(h) if grid => (
                if h.processors.as_ref().is_some_and(|g| g.expanded) {
                    "‹  All charts"
                } else {
                    "‹  Overview"
                }
                .into(),
                true,
            ),
            focus::Target::System(history) => (
                history
                    .latest
                    .filter(|s| s.cores > 0)
                    .map(|s| format!("{} logical CPUs  ›", s.cores))
                    .unwrap_or_default(),
                history.latest.is_some(),
            ),
        };
        if system.is_some() {
            let ticks = windows_sys::Win32::System::SystemInformation::GetTickCount64();
            draw(
                dc,
                &processors::uptime(ticks),
                rect(p(126), p(8), w - p(201), p(40)),
                a.fonts[0],
                t.muted,
                DT_CENTER,
            );
        }
        let overall = system
            .filter(|_| grid)
            .and_then(|s| s.points.last()?.1)
            .map(|v| format!("CPU  {v:.1}%  ·  1 s"));
        let status = watch.stopped.or(overall.as_deref()).unwrap_or(if ready {
            "Watching  ·  1 s"
        } else {
            "Sampling…"
        });
        let ink = if watch.stopped.is_some() {
            t.amber
        } else {
            t.teal
        };
        draw(
            dc,
            status,
            rect(p(126), p(8), w - p(72), p(40)),
            a.fonts[2],
            ink,
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        let overview = system.is_some() && !grid;
        if overview {
            draw(
                dc,
                "Disk + net  ›",
                rect(w - p(275), p(53), w - p(165), p(94)),
                a.fonts[2],
                t.teal,
                DT_CENTER,
            );
        }
        if let Some(graphs) = system.and_then(|s| s.processors.as_deref()) {
            self.processor_header(graphs);
        } else {
            draw(
                dc,
                if overview && w < p(495) {
                    "Overview"
                } else {
                    &watch.name
                },
                rect(p(19), p(53), w - p(if overview { 275 } else { 165 }), p(94)),
                a.fonts[1],
                t.text,
                DT_LEFT,
            );
        }
        draw(
            dc,
            &detail,
            rect(w - p(159), p(53), w - p(20), p(94)),
            a.fonts[2],
            if system.is_some() { t.teal } else { t.muted },
            DT_RIGHT,
        );
        let values = match &watch.target {
            focus::Target::Group(_) => return,
            focus::Target::System(history) => {
                if let Some(graphs) = &history.processors {
                    self.processor_grid(graphs, history.kernel, history.latest);
                    return;
                }
                let Some(sample) = history.latest else { return };
                self.charts(history.points.iter().copied(), true);
                let ram = sample
                    .ram
                    .filter(|&(free, total)| free <= total && total > 0);
                let gib = |bytes: Option<u64>| {
                    bytes
                        .map(|n| format!("{:.1} GiB", n as f64 / 1073741824.))
                        .unwrap_or_else(|| "—".into())
                };
                [
                    ("In use", gib(ram.map(|(free, total)| total - free))),
                    ("Available", gib(ram.map(|(free, _)| free))),
                    ("Total memory", gib(ram.map(|(_, total)| total))),
                ]
            }
            focus::Target::Process { history, .. } => {
                let Some(&(reading, _)) = history.points.last() else {
                    return;
                };
                let mib = |bytes: u64| bytes as f64 / 1048576.;
                self.charts(
                    history
                        .points
                        .iter()
                        .map(|(r, cpu)| (r.at, *cpu, Some(mib(r.working)))),
                    false,
                );
                let ticks = reading.ticks / 10_000_000;
                [
                    ("Private", format!("{:.1} MiB", mib(reading.private))),
                    (
                        "Handles",
                        reading
                            .handles
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "—".into()),
                    ),
                    (
                        "CPU time",
                        format!(
                            "{:02}:{:02}:{:02}",
                            ticks / 3600,
                            ticks / 60 % 60,
                            ticks % 60
                        ),
                    ),
                ]
            }
        };
        let step = (w - p(36)) / 3;
        for (i, (key, value)) in values.iter().enumerate() {
            let x = p(20) + step * i as i32;
            draw(
                dc,
                key,
                rect(x, h - p(61), x + step, h - p(38)),
                a.fonts[0],
                t.muted,
                DT_LEFT,
            );
            draw(
                dc,
                value,
                rect(x, h - p(39), x + step, h - p(10)),
                a.fonts[3],
                t.text,
                DT_LEFT,
            );
        }
    }

    unsafe fn history_curve(
        &self,
        samples: impl ExactSizeIterator<Item = GraphPoint>,
        bounds: RECT,
        (now, span): (Instant, f64),
        scale: f64,
        first: bool,
        color: u32,
    ) {
        let t = self.a.theme;
        let (x, right, base) = (bounds.left, bounds.right, bounds.bottom);
        let height = (base - bounds.top).max(1);
        for y in [base - height, base - height / 2, base] {
            self.fill(x, y, right - x, 1, t.line);
        }
        let mut points = Vec::with_capacity(samples.len() + 2);
        let mut prior = None;
        for (at, a, b) in samples {
            if prior.is_some_and(|t| at.saturating_duration_since(t).as_secs() >= 3) {
                self.plot(&mut points, base, color, t.panel);
            }
            prior = Some(at);
            let Some(v) = (if first { a } else { b }) else {
                self.plot(&mut points, base, color, t.panel);
                continue;
            };
            points.push(POINT {
                x: right
                    - (now.saturating_duration_since(at).as_secs_f64() / span * (right - x) as f64)
                        .round() as i32,
                y: base - ((v / scale).clamp(0., 1.) * height as f64).round() as i32,
            });
        }
        self.plot(&mut points, base, color, t.panel);
    }

    unsafe fn charts(
        &self,
        samples: impl DoubleEndedIterator<Item = GraphPoint> + ExactSizeIterator + Clone,
        system: bool,
    ) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let Some((now, cpu, memory)) = samples.clone().next_back() else {
            return;
        };
        let span = now
            .saturating_duration_since(samples.clone().next().unwrap().0)
            .as_secs_f64()
            .clamp(5., 60.);
        for processor in [true, false] {
            let (l, r, c, caption, value) = if processor {
                (
                    p(18),
                    w / 2 - p(6),
                    t.teal,
                    "CPU",
                    cpu.map(|v| format!("{v:.1}%"))
                        .unwrap_or_else(|| "—".into()),
                )
            } else {
                (
                    w / 2 + p(6),
                    w - p(18),
                    t.blue,
                    if system { "Memory  ›" } else { "Working set" },
                    memory
                        .map(|v| {
                            if system {
                                format!("{v:.1}%")
                            } else {
                                format!("{v:.1} MiB")
                            }
                        })
                        .unwrap_or_else(|| "—".into()),
                )
            };
            let bottom = h - p(68);
            rounded(dc, rect(l, p(100), r, bottom), p(16), t.panel, t.line);
            let (x, right) = (l + p(14), r - p(14));
            self.label(caption, x, 109, right - x, 2, t.muted);
            draw(
                dc,
                &value,
                rect(x, p(130), right, p(164)),
                a.fonts[1],
                c,
                DT_LEFT,
            );
            let get = |(_, load, memory): GraphPoint| if processor { load } else { memory };
            let base = bottom - p(31);
            let height = (base - p(173)).max(1);
            let peak = samples.clone().filter_map(get).reduce(f64::max);
            let scale = if system {
                if let Some(v) = peak {
                    draw(
                        dc,
                        &format!("Peak {v:.1}%"),
                        rect(x + p(70), p(109), right, p(133)),
                        a.fonts[0],
                        t.muted,
                        DT_RIGHT,
                    );
                }
                if processor {
                    [5., 10., 25., 50., 100.]
                        .into_iter()
                        .find(|&limit| limit >= peak.unwrap_or(0.))
                        .unwrap_or(100.)
                } else {
                    100.
                }
            } else {
                peak.unwrap_or(0.).max(1.)
            };
            self.history_curve(
                samples.clone(),
                rect(x, base - height, right, base),
                (now, span),
                scale,
                processor,
                c,
            );
            let label = if system {
                format!("Scale 0–{scale:.0}%")
            } else if processor {
                format!("Scale 0–{scale:.1}%")
            } else {
                format!("Scale 0–{scale:.1} MiB")
            };
            draw(
                dc,
                &label,
                rect(x, base + p(4), right, bottom),
                a.fonts[0],
                t.muted,
                DT_LEFT,
            );
            draw(
                dc,
                &format!("{span:.0} s"),
                rect(x, base + p(4), right, bottom),
                a.fonts[2],
                t.muted,
                DT_RIGHT,
            );
        }
    }
    unsafe fn sidebar(&self, top: i32, bottom: i32) {
        let a = self.a;
        let side = a.nav_width();
        if side == 0 {
            return;
        }
        let dc = self.dc;
        let t = a.theme;
        let p = |v| a.px(v);
        fill(dc, rect(0, top, side, bottom), t.panel);
        fill(dc, rect(side - 1, top, side, bottom), t.line);
        if top == 0 && side > p(80) {
            draw(
                dc,
                "Pulse",
                rect(p(58), p(10), side - p(48), p(53)),
                a.fonts[1],
                t.text,
                DT_LEFT,
            );
            let mark = rect(p(16), p(16), p(48), p(48));
            rounded(dc, mark, p(15), t.accent, t.accent);
            for (i, height) in [8, 18, 12, 6].into_iter().enumerate() {
                let x = p(23 + i as i32 * 5);
                let bar = rect(x, p(32 - height / 2), x + p(3), p(32 + height / 2));
                rounded(dc, bar, p(3), t.on_accent, t.on_accent);
            }
        }
        for id in [NAV_FIRST + 6, NAV_FIRST + 10] {
            let (next, _) = a.nav_row(id);
            let (previous, height) = a.nav_row(id - 1);
            let y = (next + previous + height) / 2;
            if (top..bottom).contains(&y) {
                fill(dc, rect(p(16), y, side - p(16), y + 1), t.line);
            }
        }
    }
    unsafe fn badge(&self) {
        let a = self.a;
        let t = a.theme;
        let p = |v| a.px(v);
        let dc = self.dc;
        let (heading, count, matches) = if let Some(review) = &a.review {
            ("Recent exits", a.exits.len(), review.list.len())
        } else {
            (
                if a.view.filter == "is:alert" {
                    "Alerts"
                } else if a.view.filter == "is:pinned" {
                    "Pinned"
                } else {
                    "Processes"
                },
                a.view.snap.as_ref().map_or(0, |s| s.rows.len()),
                a.view.matches,
            )
        };
        let side = a.nav_width();
        draw(
            dc,
            heading,
            rect(
                side + p(18),
                p(10),
                side + p(if a.review.is_some() { 168 } else { 141 }),
                p(53),
            ),
            a.fonts[1],
            t.text,
            DT_LEFT,
        );
        let title = if (a.view.snap.is_none() || a.view.waiting_for_cpu) && a.review.is_none() {
            "…".into()
        } else if a.query().is_empty() {
            count.to_string()
        } else if a.review.is_some() || (a.view.limits.enabled() && count >= 1000) {
            format!("{matches}/{count}")
        } else {
            format!("{matches} / {count}")
        };
        let x = if a.review.is_some() {
            172
        } else if matches!(heading, "Pinned" | "Alerts") {
            106
        } else {
            141
        };
        let alert = a.alert_rect();
        let end = alert.map_or(a.metric_left() - p(13), |r| r.left - p(5));
        let badge = rect(
            side + p(x),
            p(21),
            (side + p(x + 18 + title.len() as i32 * 8)).min(end),
            p(44),
        );
        let base = if t.contrast {
            t.bg
        } else {
            mix(t.bg, t.teal, 11)
        };
        rounded(dc, badge, p(22), base, base);
        draw(dc, &title, badge, a.fonts[2], t.teal, DT_CENTER);
        if let Some(r) = alert {
            let hits = a.view.alert_count;
            let ink = if hits > 0 { t.amber } else { t.muted };
            let bg = if t.contrast { t.bg } else { mix(t.bg, ink, 12) };
            rounded(
                dc,
                r,
                p(22),
                bg,
                if a.query() == "is:alert" { ink } else { bg },
            );
            let split = r.left + p(26);
            draw(
                dc,
                "\u{ea8f}",
                rect(r.left + p(3), r.top, split, r.bottom),
                a.fonts[4],
                ink,
                DT_CENTER,
            );
            let label = if hits > 999 {
                "999+".to_string()
            } else {
                hits.to_string()
            };
            draw(
                dc,
                &label,
                rect(split - p(2), r.top, r.right - p(4), r.bottom),
                a.fonts[2],
                ink,
                DT_CENTER,
            );
        }
    }
    unsafe fn render(&self, damage: RECT, screen: HDC) {
        let a = self.a;
        let t = a.theme;
        let (w, h) = (a.width, a.height);
        let p = |v| a.px(v);
        let dc = self.dc;
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        if damage.left < a.nav_width() {
            self.sidebar(0, p(TABLE_Y));
        }
        if damage.top < p(OVERVIEW) {
            if damage.left < a.metric_left() && damage.right > a.nav_width() {
                self.badge();
            }
            if damage.right > a.metric_left() {
                let card = a.card_width();
                self.metric(a.metric_left(), card, true);
                if damage.right > a.memory_left() {
                    self.metric(a.memory_left(), card, false);
                }
            }
        }
        if damage.bottom <= p(OVERVIEW) {
            return;
        }
        // A graph and a single inspector card can share one WM_PAINT.
        // rcPaint spans both, but the window DC retains the exact update region.
        if RectVisible(screen, &rect(a.nav_width(), p(OVERVIEW), w, p(TABLE_Y))) != 0 {
            if a.review.is_some() {
                self.label(
                    "Exited in the last minute",
                    a.nav_width() + p(20),
                    71,
                    p(240),
                    2,
                    t.muted,
                );
            }
            let focus = GetFocus() == a.edit;
            let search_box = a.search_box();
            rounded(
                dc,
                search_box,
                p(14),
                t.panel,
                if focus { t.teal } else { t.edge },
            );
            if focus {
                self.fill(
                    search_box.left + p(8),
                    search_box.bottom - p(2),
                    search_box.right - search_box.left - p(16),
                    p(2),
                    t.teal,
                );
            }
            self.fill(
                a.nav_width() + p(16),
                p(TABLE_Y) - 1,
                w - a.nav_width() - p(32),
                1,
                t.line,
            );
        }
        if damage.bottom <= p(TABLE_Y) {
            return;
        }
        let snap = a.view.snap.as_ref();
        let stale = a.stale();
        let bottom = h - a.footer_height();
        // A compact backing bitmap stores the footer immediately after the header.
        if self.compact {
            SetViewportOrgEx(self.dc, -damage.left, p(TABLE_Y) - bottom, null_mut());
        }
        let side = a.nav_width();
        self.fill(side + p(16), bottom, w - side - p(32), 1, t.line);
        if a.expanded && RectVisible(screen, &rect(side, bottom, w, h - p(STATUS) + 1)) != 0 {
            let selected = a
                .selected
                .and_then(|key| a.view.locate(key))
                .and_then(|i| a.view.row(i));
            let x = side + p(24);
            let region = |left, right, y| rect(left, bottom + p(y), right, bottom + p(y + 24));
            if let Some(r) = selected {
                if RectVisible(screen, &rect(side, bottom, w, bottom + p(56))) != 0 {
                    let split = w - p(490);
                    let name_x = if let Some(icon) = a.icons.cached(r.key) {
                        DrawIconEx(
                            dc,
                            x,
                            bottom + p(12),
                            icon,
                            p(32),
                            p(32),
                            0,
                            null_mut(),
                            DI_NORMAL,
                        );
                        x + p(44)
                    } else {
                        x
                    };
                    draw(
                        dc,
                        &r.name,
                        region(name_x, split - p(12), 5),
                        a.fonts[2],
                        t.text,
                        DT_LEFT,
                    );
                    let identity = format!(
                        "PID {}  ·  Parent PID {}  ·  Started {}",
                        r.key.pid,
                        r.parent,
                        actions::started(r.key.born)
                    );
                    draw(
                        dc,
                        &identity,
                        region(split, w - p(70), 5),
                        a.fonts[0],
                        t.muted,
                        DT_RIGHT,
                    );
                    let summary = if !a.file_summary.is_empty() {
                        a.file_summary.as_str()
                    } else if a.has_path {
                        "File details unavailable    ·    Alt+Enter to inspect"
                    } else {
                        "File information   ·   Alt+Enter"
                    };
                    draw(
                        dc,
                        summary,
                        region(name_x, w - p(70), 26),
                        a.fonts[0],
                        t.muted,
                        DT_LEFT,
                    );
                }
                let d = r.details;
                for i in 0..5 {
                    let card = a.detail_card(i);
                    if RectVisible(screen, &card) == 0 {
                        continue;
                    }
                    let (label, value, ink) = match i {
                        0 => ("CPU time", Some(r.cpu_time()), t.teal),
                        1 => (
                            "Private memory",
                            d.map(|v| format!("{:.1} MiB", v.private_bytes as f64 / 1048576.)),
                            t.blue,
                        ),
                        2 => ("Handles", d.map(|v| v.handles.to_string()), t.text),
                        3 => ("Session", d.map(|v| v.session.to_string()), t.text),
                        _ => ("Age", r.age.map(crate::timing::age_label), t.teal),
                    };
                    let (left, right) = (card.left, card.right);
                    rounded(dc, card, p(12), t.panel, t.line);
                    draw(
                        dc,
                        label,
                        region(left + p(10), right - p(5), 58),
                        a.fonts[0],
                        t.muted,
                        DT_LEFT,
                    );
                    draw(
                        dc,
                        value.as_deref().unwrap_or("—"),
                        region(left + p(10), right - p(5), 78),
                        a.fonts[2],
                        ink,
                        DT_LEFT,
                    );
                }
            } else {
                draw(
                    dc,
                    "Select a process to see its details",
                    region(x, w - p(24), 8),
                    a.fonts[2],
                    t.muted,
                    DT_LEFT,
                );
            }
            self.fill(side + p(16), h - p(STATUS), w - side - p(32), 1, t.line);
        }
        if RectVisible(screen, &rect(0, h - p(STATUS), w, h)) == 0 {
            return;
        }
        let (status, c) = if a.manual_table() && (a.error || snap.is_none()) {
            ("Refresh needed    ·    Press F5".into(), t.amber)
        } else if !a.manual_table() && (a.error || snap.is_some() && stale) {
            (
                snap.map(|s| {
                    format!(
                        "Last updated {} s ago  ·  Actions paused",
                        s.at.elapsed().as_secs()
                    )
                })
                .unwrap_or_else(|| "Waiting for Windows…".into()),
                t.amber,
            )
        } else if let Some((msg, _)) = &a.notice {
            (msg.clone(), t.text)
        } else if a.searching_files() {
            ("Searching process files…".into(), t.teal)
        } else if !a.suspensions.is_empty() {
            (
                format!(
                    "{} suspended by Pulse    ·    … → Resume all",
                    a.suspensions.len()
                ),
                t.amber,
            )
        } else if let Some(s) = snap.filter(|_| a.manual_table()) {
            let time = crate::timing::sample_time(s.at);
            let mode = if a.review.is_some() {
                "Read-only"
            } else if a.pace == Pace::Graphs {
                "List paused"
            } else if a.view.frozen {
                "Order frozen"
            } else {
                "Snapshot"
            };
            let hint = if stale && a.review.is_none() {
                "Actions paused    ·    F5 to refresh"
            } else if s.fallback && a.review.is_some() {
                "Exit tracking unavailable"
            } else if a.review.is_none()
                && (a.pace == Pace::Graphs || s.cpu.is_none())
                && !s.rows.iter().any(|r| r.cpu.is_some())
            {
                "F5 again for process CPU"
            } else if a.pace == Pace::Graphs {
                "Live graphs    ·    F5 to refresh"
            } else {
                "F5 to refresh"
            };
            (
                format!("{mode} {time}    ·    {hint}"),
                if stale || a.review.is_some() {
                    t.amber
                } else {
                    t.teal
                },
            )
        } else if a.review.is_some() {
            if snap.is_some_and(|s| s.fallback) {
                (
                    "Exit tracking unavailable in compatibility mode".into(),
                    t.amber,
                )
            } else {
                let age = a
                    .table_position()
                    .and_then(|pos| a.exit_at(pos))
                    .and_then(|e| e.row.age);
                let label = age.map_or_else(
                    || "Read-only    ·    Last sampled values before exit".into(),
                    |age| {
                        format!(
                            "Read-only    ·    Age at last sighting  {}",
                            crate::timing::age_label(age)
                        )
                    },
                );
                (label, t.amber)
            }
        } else if matches!(a.selected_id(), Some(Identity::App(_))) {
            let hint = "Enter to toggle  ·  Select a process for actions";
            (hint.into(), t.teal)
        } else if let Some(s) = snap {
            let mode = if a.view.waiting_for_cpu {
                "Search active"
            } else if a.view.frozen {
                "Order frozen"
            } else if a.view.order.is_empty() {
                "No matches"
            } else {
                "Live"
            };
            let timing = if a.view.waiting_for_cpu || (s.cpu.is_none() && a.history.len() < 2) {
                "Sampling CPU…"
            } else if s.fallback {
                "Compatibility mode"
            } else if a.pace == Pace::Auto && a.active_window {
                match a.auto_seconds {
                    7 => "Auto · 7 s refresh",
                    5 => "Auto · 5 s refresh",
                    3 => "Auto · 3 s refresh",
                    _ => "Auto · 1 s refresh",
                }
            } else if a.interval().as_secs() == 1 {
                "1 s refresh"
            } else {
                "5 s refresh"
            };
            let recording = if a.app_log.is_some() {
                "    ·    App history on"
            } else {
                ""
            };
            let status = if let Some(time) = a.view.baseline_time() {
                format!("{mode}    ·    Baseline {time}    ·    {timing}{recording}")
            } else {
                format!("{mode}    ·    {timing}{recording}")
            };
            (status, t.teal)
        } else {
            ("Reading processes…".into(), t.muted)
        };
        let center = h - p(STATUS) / 2;
        rounded(
            dc,
            rect(p(21), center - p(4), p(29), center + p(4)),
            p(8),
            c,
            c,
        );
        let status_area = rect(
            p(38),
            h - p(STATUS),
            w - p(if a.selected_position().is_some() {
                275
            } else {
                220
            }),
            h,
        );
        draw(dc, &status, status_area, a.fonts[2], c, DT_LEFT);
        if a.selected_position().is_none() {
            draw(
                dc,
                if a.review.is_some() {
                    if a.table_position().is_some() {
                        "Ctrl+C to copy summary"
                    } else {
                        if a.query().is_empty() {
                            "F6 for navigation"
                        } else {
                            "Esc to clear search"
                        }
                    }
                } else if a.view.order.is_empty() && !a.query().is_empty() {
                    "Esc to clear search"
                } else {
                    "Right-click for actions"
                },
                rect(w - p(211), h - p(STATUS), w - p(22), h),
                a.fonts[0],
                t.muted,
                DT_RIGHT,
            );
        }
    }
}
impl App {
    pub(super) unsafe fn draw_menu_item(
        &self,
        item: &DRAWITEMSTRUCT,
        name: &[u16],
        keys: &[u16],
        submenu: bool,
    ) {
        let dc = item.hDC;
        let saved = SaveDC(dc);
        let t = self.theme;
        let p = |v| self.px(v);
        let mut r = item.rcItem;
        let mid = (r.top + r.bottom) / 2;
        let disabled = item.itemState & (ODS_DISABLED | ODS_GRAYED) != 0;
        let selected = !disabled && item.itemState & ODS_SELECTED != 0;
        let heading = item.itemID as usize == menu::leaders::HEADER;
        let ink = if disabled && !heading {
            mix(t.panel, t.muted, 70)
        } else if matches!(item.itemID as usize, END | END_TREE) {
            t.danger
        } else {
            t.text
        };
        fill(dc, r, t.panel);
        if name.is_empty() {
            fill(
                dc,
                rect(r.left + p(10), mid, r.right - p(10), mid + 1),
                t.line,
            );
        } else {
            if selected {
                let mut tile = r;
                InflateRect(&mut tile, -p(4), -p(1));
                rounded(dc, tile, p(10), t.selected, t.selected);
            }
            SetBkMode(dc, TRANSPARENT as i32);
            if item.itemState & ODS_CHECKED != 0 {
                let x = r.left + p(17);
                stroke(
                    dc,
                    t.teal,
                    p(2),
                    &[
                        POINT {
                            x: x - p(5),
                            y: mid,
                        },
                        POINT {
                            x: x - p(1),
                            y: mid + p(4),
                        },
                        POINT {
                            x: x + p(6),
                            y: mid - p(4),
                        },
                    ],
                );
            }
            // Windows paints its own black arrow after WM_DRAWITEM.
            if submenu && t.dark {
                let base = if selected {
                    t.teal
                } else {
                    mix(t.panel, t.muted, 78)
                };
                let tile = rect(r.right - p(16), mid - p(8), r.right - p(1), mid + p(7));
                rounded(dc, tile, p(6), base, base);
            }
            r.left += p(33);
            r.right -= p(15);
            let font = if heading || item.itemID as usize == DETAILS {
                self.fonts[2]
            } else {
                self.fonts[0]
            };
            SelectObject(dc, font);
            SetTextColor(dc, ink);
            let prefix = if item.itemState & ODS_NOACCEL != 0 {
                DT_HIDEPREFIX
            } else {
                0
            };
            let leader = menu::leaders::is_row(item.itemID as usize);
            let mut title = r;
            let mut keys = keys;
            if leader {
                // Leader captions put a second tab between the PID and usage.
                if let Some(at) = keys.iter().position(|&c| c == 9) {
                    let mut pid = r;
                    pid.right -= p(111);
                    pid.left = pid.right - p(102);
                    SetTextColor(dc, if disabled { ink } else { t.muted });
                    DrawTextW(
                        dc,
                        keys.as_ptr(),
                        at as i32,
                        &mut pid,
                        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_RIGHT,
                    );
                    SetTextColor(dc, ink);
                    keys = &keys[at + 1..];
                }
                title.right -= p(213);
            }
            DrawTextW(
                dc,
                name.as_ptr(),
                name.len() as i32,
                &mut title,
                DT_SINGLELINE | DT_VCENTER | prefix | if leader { DT_END_ELLIPSIS } else { 0 },
            );
            if !keys.is_empty() {
                SelectObject(dc, self.fonts[0]);
                SetTextColor(
                    dc,
                    if disabled && !heading {
                        ink
                    } else if leader {
                        t.teal
                    } else {
                        t.muted
                    },
                );
                DrawTextW(
                    dc,
                    keys.as_ptr(),
                    keys.len() as i32,
                    &mut r,
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_RIGHT,
                );
            }
        }
        RestoreDC(dc, saved);
    }

    unsafe fn paint_monitor(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        let screen = BeginPaint(self.h, &mut ps);
        let side = self.nav_width();
        let navigation = ps.rcPaint.left < side;
        let left = if navigation { 0 } else { side };
        let width = self.width - left;
        let height = self.height;
        // Reuse a single surface at ordinary sizes. Large or transient layouts
        // must never pin a full-screen bitmap after a resize or minimize.
        let cache =
            !self.paused && width > 0 && height > 0 && width.saturating_mul(height) <= 1024 * 1024;
        let spare = self
            .overview
            .take()
            .filter(|s| cache && s.width >= width && s.height == height);
        let render = |dc, offset| {
            let canvas = Canvas {
                a: self,
                dc,
                compact: false,
            };
            let saved = SaveDC(dc);
            if navigation {
                SetBkMode(dc, TRANSPARENT as i32);
                canvas.sidebar(0, self.height);
            }
            if side > 0 {
                SetViewportOrgEx(dc, side - offset, 0, null_mut());
                IntersectClipRect(dc, 0, 0, self.page_width(), self.height);
            }
            if let Some(watch) = self.watch.as_ref() {
                canvas.monitor(watch, screen);
            } else if let Some(view) = self.family() {
                canvas.family_view(view);
            } else if let Some(view) = self.threads() {
                canvas.thread_view(view);
            } else if let Some(view) = self.windows() {
                canvas.window_list_view(view);
            } else if let Some(view) = self.app_history() {
                canvas.app_history_view(view);
            } else if let Some(users) = self.users() {
                canvas.users_view(users);
            } else if let Some(info) = self.image_info() {
                canvas.image_view(info);
            } else if let Some(g) = self.gpu() {
                canvas.gpu_view(g);
            } else if let Some(s) = self.scheduling() {
                canvas.scheduling_view(s);
            } else if let Some(c) = self.catalog() {
                canvas.catalog_view(c);
            } else if let Some(n) = self.network() {
                canvas.network_view(n);
            } else if let Some(file) = self.file_lookup() {
                canvas.file_users(file);
            } else {
                canvas.cpu_history();
            }
            if let Some(id) = self.nav_page().filter(|_| navigation) {
                let section = match id - NAV_FIRST {
                    0..=5 => "Activity",
                    6..=9 => "Monitoring",
                    _ => "System",
                };
                draw(
                    dc,
                    section,
                    rect(self.px(18), self.px(9), self.px(122), self.px(39)),
                    self.fonts[2],
                    self.theme.muted,
                    DT_LEFT,
                );
            }
            saved != 0 && RestoreDC(dc, saved) != 0
        };
        if let Some(surface) = spare.or_else(|| Surface::new(screen, width, height)) {
            let clean = render(surface.dc, left);
            BitBlt(screen, left, 0, width, height, surface.dc, 0, 0, SRCCOPY);
            if cache && clean {
                self.overview = Some(surface);
            }
        } else {
            render(screen, 0);
        }
        EndPaint(self.h, &ps);
    }
    pub(super) fn card_width(&self) -> i32 {
        ((self.width - self.nav_width() - self.px(345)) / 2).min(self.px(278))
    }
    fn alert_rect(&self) -> Option<RECT> {
        (self.live_table() && self.view.limits.enabled()).then(|| {
            let right = self.metric_left() - self.px(10);
            rect(right - self.px(62), self.px(20), right, self.px(45))
        })
    }
    pub(super) unsafe fn over_alerts(&self, pt: POINT) -> bool {
        self.alert_rect().is_some_and(|r| PtInRect(&r, pt) != 0)
    }
    pub(super) fn metric_left(&self) -> i32 {
        self.width - self.px(46) - 2 * self.card_width()
    }
    pub(super) fn detail_card(&self, index: usize) -> RECT {
        let side = self.nav_width();
        let bottom = self.height - self.footer_height();
        let step = (self.width - side - self.px(32)) / 5;
        let left = side + self.px(16) + step * index as i32;
        rect(
            left,
            bottom + self.px(57),
            left + step - self.px(5),
            bottom + self.px(104),
        )
    }
    pub(super) unsafe fn paint(&mut self) {
        if self.watch.is_some() || self.panel.is_some() {
            self.paint_monitor();
            return;
        }
        let mut ps = PAINTSTRUCT::default();
        let screen = BeginPaint(self.h, &mut ps);
        let header = self.px(TABLE_Y);
        let footer = self.footer_height();
        let bottom = self.height - footer;
        // Keep header-only updates proportional to the damaged region. In
        // particular a search count fits between the sidebar and the graphs.
        let damage = ps.rcPaint;
        let header_only = damage.bottom <= header;
        let left = damage.left;
        let width = damage.right - left;
        let height = if header_only {
            damage.bottom
        } else {
            header + footer
        };
        // A 32-bit overview bitmap may retain at most 512 KiB. Broader
        // layouts, footer updates and resizes use transient storage.
        let cache = !self.paused
            && height == self.px(OVERVIEW)
            && width > 0
            && width.saturating_mul(height) <= 128 * 1024;
        let spare = if cache {
            self.overview
                .take()
                .filter(|s| s.width >= width && s.height == height)
        } else {
            None
        };
        if let Some(surface) = spare.or_else(|| Surface::new(screen, width, height)) {
            let mem = surface.dc;
            let saved = if cache { SaveDC(mem) } else { 0 };
            SetViewportOrgEx(mem, -left, 0, null_mut());
            Canvas {
                a: self,
                dc: mem,
                compact: true,
            }
            .render(damage, screen);
            SetViewportOrgEx(mem, 0, 0, null_mut());
            if damage.top < header {
                BitBlt(
                    screen,
                    left,
                    0,
                    width,
                    header.min(height),
                    mem,
                    0,
                    0,
                    SRCCOPY,
                );
            }
            if damage.bottom > bottom {
                BitBlt(screen, left, bottom, width, footer, mem, 0, header, SRCCOPY);
            }
            if !header_only && damage.top < bottom {
                // The list view owns its pixels and paints them independently.
                let margins = RECT {
                    left: 0,
                    top: header,
                    right: self.width,
                    bottom,
                };
                fill(screen, margins, self.theme.bg);
            }
            // Never retain an app font, viewport, clip or brush across frames.
            if saved != 0 && RestoreDC(mem, saved) != 0 {
                self.overview = Some(surface);
            }
        } else {
            Canvas {
                a: self,
                dc: screen,
                compact: false,
            }
            .render(damage, screen);
        }
        if !header_only
            && damage.left < self.nav_width()
            && damage.top < self.height - self.px(STATUS)
        {
            Canvas {
                a: self,
                dc: screen,
                compact: false,
            }
            .sidebar(header, self.height - self.px(STATUS));
        }
        EndPaint(self.h, &ps);
    }
    pub(super) fn empty_table_message(&self) -> (&'static str, &'static str) {
        use crate::model::FilterKind;
        if self.review.is_none() && self.view.snap.is_none() {
            if self.manual_table() || self.error {
                return (
                    "Waiting for a process list",
                    "Press F5 to request a fresh reading.",
                );
            }
            return (
                "Reading processes…",
                if self.query().is_empty() {
                    "You can search while Windows gathers the list."
                } else {
                    "Your search will apply as soon as the list is ready."
                },
            );
        }
        if self.review.is_none() && self.view.waiting_for_cpu {
            return (
                "Measuring CPU usage…",
                if self.manual_table() {
                    "Press F5 to take a second reading."
                } else {
                    "CPU filters need two readings. Your search is active."
                },
            );
        }
        let kind = self
            .review
            .as_ref()
            .map_or(self.view.filter_kind, |r| r.list.filter_kind);
        match kind {
            FilterKind::File if self.review.is_some() => (
                "File searches use live processes",
                "Choose All processes to search executable files.",
            ),
            FilterKind::File if self.lookup_pending => (
                "Searching process files…",
                "Results appear as files are checked.",
            ),
            FilterKind::File if self.query().ends_with(':') => (
                "Enter a search term",
                "Try company:microsoft, desc:browser or path:program files",
            ),
            FilterKind::File => (
                "No matching process files",
                "Some process paths or file details may be unavailable.",
            ),
            FilterKind::Invalid => (
                "Check the filter",
                "Try cpu>=5% or mem>500MiB   ·   Ctrl+K for filters",
            ),
            FilterKind::Comparison if self.review.is_some() => (
                "Memory comparisons use live processes",
                "Choose All processes and press Ctrl+Shift+B to compare memory.",
            ),
            FilterKind::Comparison
                if self.manual_table() && self.view.baseline_time().is_none() && self.stale() =>
            {
                (
                    "Refresh before setting a baseline",
                    "Press F5, then Enter in search to compare memory.",
                )
            }
            FilterKind::Comparison if self.view.baseline_time().is_none() => (
                "Set a memory baseline",
                "Press Enter in search or Ctrl+Shift+B to start comparing.",
            ),
            FilterKind::Comparison if self.manual_table() => (
                "No matches in this snapshot",
                "Press F5 to compare a new reading with the baseline.",
            ),
            FilterKind::Comparison => (
                "Watching for matches",
                "Results update with each sample. Press Esc to clear the filter.",
            ),
            _ => match self.query() {
                "" if self.manual_table() && self.review.is_some() => (
                    "No recent exits",
                    "Press F5 to check for exits since the previous sample.",
                ),
                "" if self.review.is_some() => (
                    "No recent exits",
                    "Processes seen leaving the list will appear here.",
                ),
                "is:alert" if self.review.is_some() => (
                    "Alerts use the process table",
                    "Choose All processes to see resource alerts.",
                ),
                "is:alert" if !self.view.limits.enabled() => (
                    "Resource alerts are off",
                    "Press Ctrl+Shift+A to choose a CPU or RAM limit.",
                ),
                "is:alert" if self.manual_table() => (
                    "No alerts in this snapshot",
                    "Press F5 to check again or Ctrl+Shift+A to adjust limits.",
                ),
                "is:alert" => (
                    "No processes at the limit",
                    "Press Ctrl+Shift+A to adjust alerts or Esc to clear the filter.",
                ),
                "is:pinned" if self.live_table() => (
                    "No pinned processes",
                    "Choose All processes, then right-click a row and select Pin process.",
                ),
                "is:hung" if self.manual_table() => (
                    "No stalled windows in this snapshot",
                    "Press F5 to check visible windows. Esc shows all processes.",
                ),
                "is:hung" => (
                    "No unresponsive windows found",
                    "Pulse keeps checking visible windows. Esc shows all processes.",
                ),
                _ => ("No matching processes", "Press Esc to clear the search"),
            },
        }
    }
    pub(super) unsafe fn draw_cell(&mut self, d: &mut NMLVCUSTOMDRAW) -> isize {
        let t = self.theme;
        #[cfg(feature = "startup-trace")]
        match d.nmcd.dwDrawStage {
            CDDS_PREPAINT if self.table_len() > 0 => {
                checkpoint!("paint_start");
                // Native contrast rendering needs no item callbacks, but
                // the diagnostic still needs the end of this paint.
                if t.contrast {
                    return CDRF_NOTIFYPOSTPAINT as isize;
                }
            }
            CDDS_POSTPAINT if self.table_len() > 0 => checkpoint!("paint"),
            _ => {}
        }
        if t.contrast {
            return 0;
        }
        match d.nmcd.dwDrawStage {
            CDDS_PREPAINT => {
                let head = self.header();
                for (i, id) in self.table_columns().iter().enumerate() {
                    let r = &mut self.columns[id];
                    send(head, HDM_GETITEMRECT, i, ptr(r));
                    MapWindowPoints(head, self.list, (r as *mut RECT).cast(), 2);
                }
                return (CDRF_NOTIFYITEMDRAW | CDRF_NOTIFYPOSTPAINT) as isize;
            }
            CDDS_POSTPAINT => {
                // Remove the native column dividers that extend past short lists.
                let count = self.table_len();
                if count > send(self.list, LVM_GETCOUNTPERPAGE, 0, 0) as usize {
                    return 0;
                }
                let mut area = RECT::default();
                GetClientRect(self.list, &mut area);
                area.top = self.columns[0].bottom;
                if count > 0 {
                    let mut last = RECT::default();
                    if send(self.list, LVM_GETITEMRECT, count - 1, ptr(&mut last)) == 0 {
                        return 0;
                    }
                    area.top = last.bottom;
                }
                let dc = d.nmcd.hdc;
                let saved = SaveDC(dc);
                fill(dc, area, t.panel);
                if count == 0
                    && (self.view.snap.is_none()
                        || self.review.is_some()
                        || !self.query().is_empty())
                {
                    let (title, hint) = self.empty_table_message();
                    SetBkMode(dc, TRANSPARENT as i32);
                    draw(
                        dc,
                        title,
                        rect(
                            area.left,
                            area.top + self.px(18),
                            area.right,
                            area.top + self.px(48),
                        ),
                        self.fonts[2],
                        t.text,
                        DT_CENTER,
                    );
                    draw(
                        dc,
                        hint,
                        rect(
                            area.left,
                            area.top + self.px(46),
                            area.right,
                            area.top + self.px(68),
                        ),
                        self.fonts[0],
                        t.muted,
                        DT_CENTER,
                    );
                }
                RestoreDC(dc, saved);
                return 0;
            }
            CDDS_ITEMPREPAINT => {}
            _ => return 0,
        }
        let i = d.nmcd.dwItemSpec;
        let group = self.review.is_none() && self.view.row(i).is_none();
        let dpi = self.dpi;
        let p = |v: i32| (v * dpi + 48) / 96;
        let dc = d.nmcd.hdc;
        let r = d.nmcd.rc;
        let Some(visible) = visible_cells(dc, r, &self.columns, self.table_columns()) else {
            return CDRF_SKIPDEFAULT as isize;
        };
        let selected = send(self.list, LVM_GETITEMSTATE, i, LVIS_SELECTED as isize) != 0;
        let bg = if selected {
            t.selected
        } else if group {
            mix(t.panel, t.teal, 10)
        } else if i.is_multiple_of(2) {
            t.panel
        } else {
            t.alt
        };
        // Numeric updates change only these attributes. Clipping and icon
        // drawing in the name column still use their own saved context.
        let old_mode = SetBkMode(dc, TRANSPARENT as i32);
        let old_bg = GetBkColor(dc);
        let old_text = GetTextColor(dc);
        row_fill(dc, rect(0, r.top, self.width, r.bottom), bg);
        if selected {
            row_fill(dc, rect(0, r.top, p(3), r.bottom), t.teal);
        }
        let mid = (r.top + r.bottom) / 2;
        let font = if group { self.fonts[2] } else { self.fonts[0] };
        let old_font = SelectObject(dc, font);
        let restore = || {
            SelectObject(dc, old_font);
            SetTextColor(dc, old_text);
            SetBkColor(dc, old_bg);
            SetBkMode(dc, old_mode);
        };
        if self.review.is_some() {
            if let Some(exit) = self.exit_at(i) {
                let now = Instant::now();
                for (col, b) in self.columns[..exits::HEADERS.len()].iter().enumerate() {
                    if visible & (1 << col) == 0 {
                        continue;
                    }
                    let area = rect(b.left + p(10), r.top, b.right - p(10), r.bottom);
                    if col == 0 {
                        draw(dc, &exit.label(0, now), area, font, t.text, DT_LEFT);
                    } else {
                        let ink = match col {
                            1 => t.muted,
                            2 => t.amber,
                            5 => t.teal,
                            _ => t.text,
                        };
                        number(dc, &exit.label(col, now), area, font, ink);
                    }
                }
            }
            restore();
            return CDRF_SKIPDEFAULT as isize;
        }
        let Some(row) = self.view.display(i) else {
            restore();
            return 0;
        };
        let alerts = self.alert_cells(row, group);
        for col in self.live_columns.iter() {
            let bounds = &self.columns[col];
            let (left, right) = (bounds.left, bounds.right);
            if right - left <= p(6) || visible & (1 << col) == 0 {
                continue;
            }
            if col == 0 {
                let save = SaveDC(dc);
                if save == 0 {
                    // Never leave a column clip installed on a shared DC.
                    restore();
                    return 0;
                }
                IntersectClipRect(dc, left, r.top, right, r.bottom);
                let mut x = left + p(10);
                if self.view.mode != Mode::List {
                    x += p(14 * self.view.depth(i) as i32);
                    let marker = self.view.marker(i).trim();
                    draw(
                        dc,
                        marker,
                        rect(x - p(4), r.top, x + p(16), r.bottom),
                        self.fonts[2],
                        t.muted,
                        DT_LEFT,
                    );
                    x += p(17);
                }
                let y = mid - p(8);
                if let Some(icon) = self
                    .view
                    .icon_key(i)
                    .and_then(|k| self.icons.get(k, &self.workers.control))
                {
                    DrawIconEx(dc, x, y, icon, p(16), p(16), 0, null_mut(), DI_NORMAL);
                } else {
                    rounded(
                        dc,
                        rect(x, y + p(1), x + p(16), y + p(15)),
                        p(4),
                        mix(bg, t.blue, 9),
                        t.muted,
                    );
                    fill(dc, rect(x + p(1), y + p(5), x + p(15), y + p(6)), t.muted);
                }
                if !group && self.suspended(row.key) {
                    for dx in [24, 30] {
                        fill(
                            dc,
                            rect(x + p(dx), mid - p(6), x + p(dx + 3), mid + p(6)),
                            t.amber,
                        );
                    }
                    x += p(16);
                }
                let mut end = right - p(6);
                if row.pinned {
                    draw(
                        dc,
                        "\u{e718}",
                        rect(end - p(20), r.top, end, r.bottom),
                        self.fonts[4],
                        t.teal,
                        DT_CENTER,
                    );
                    end -= p(22);
                }
                if row.hung && self.view.check_windows() {
                    let (width, label) = if end - x >= p(223) {
                        (p(129), "Not responding")
                    } else if end - x >= p(128) {
                        (p(54), "Hung")
                    } else {
                        (p(18), "!")
                    };
                    let badge = rect(end - width, mid - p(11), end, mid + p(11));
                    let tint = mix(bg, t.amber, 13);
                    rounded(dc, badge, p(9), tint, tint);
                    draw(dc, label, badge, self.fonts[2], t.amber, DT_CENTER);
                    end -= width + p(4);
                }
                draw(
                    dc,
                    &row.name,
                    rect(x + p(24), r.top, end, r.bottom),
                    font,
                    if group { t.teal } else { t.text },
                    DT_LEFT,
                );
                RestoreDC(dc, save);
                continue;
            }
            let heat = self.heat(row, col);
            let mut ink = if col == 1 {
                t.muted
            } else if matches!(col, RAM_CHANGE | PRIVATE_CHANGE) {
                match self.view.memory_change(i, col).bytes() {
                    Some(v) if v > 0 => t.amber,
                    Some(v) if v < 0 => t.teal,
                    _ => t.muted,
                }
            } else if col == 12 && row.age.is_some_and(|s| s < 300) {
                t.teal
            } else {
                t.text
            };
            if heat > 0 {
                let accent = match col {
                    2 => t.teal,
                    3 => t.blue,
                    _ => t.amber,
                };
                if !selected {
                    row_fill(
                        dc,
                        rect(left + p(1), r.top, right - p(1), r.bottom),
                        mix(bg, accent, heat as u32),
                    );
                    if heat >= 8 {
                        ink = if t.dark {
                            accent
                        } else {
                            mix(t.text, accent, 65)
                        };
                    }
                }
            }
            if alerts & (1 << col) != 0 {
                ink = t.amber;
                row_fill(
                    dc,
                    rect(left + p(3), mid - p(6), left + p(6), mid + p(6)),
                    ink,
                );
            }
            number(
                dc,
                &self.view.label(i, col),
                rect(left + p(4), r.top, right - p(10), r.bottom),
                font,
                ink,
            );
        }
        restore();
        CDRF_SKIPDEFAULT as isize
    }
    pub(super) fn update_control_style(&self) {
        STYLE.set(Some(ControlStyle {
            theme: self.theme,
            dpi: self.dpi,
            fonts: self.fonts,
            sort: self.table_sort().0,
            desc: self.table_sort().1,
            pins: self.view.pin_count(),
            review: self.review.is_some(),
            panel_hint: if self.windows().is_some() {
                Some("Search title, app or PID")
            } else if self.app_history().is_some() {
                Some("Search app history")
            } else {
                self.catalog().map(|c| {
                    if c.services() {
                        "Search services or PID"
                    } else {
                        "Search startup apps"
                    }
                })
            },
            columns: self.table_columns(),
        }));
    }
}
// Windows can ask a child to paint synchronously while App is already
// mutably borrowed for layout. Keep the small, copyable paint state separate.
#[derive(Clone, Copy)]
struct ControlStyle {
    theme: Palette,
    dpi: i32,
    fonts: [HFONT; 5],
    sort: usize,
    desc: bool,
    pins: usize,
    review: bool,
    panel_hint: Option<&'static str>,
    columns: Columns,
}
thread_local! {static STYLE:std::cell::Cell<Option<ControlStyle>>=const{std::cell::Cell::new(None)};}
thread_local! {static HOT:std::cell::Cell<HWND>=const{std::cell::Cell::new(null_mut())};}
impl ControlStyle {
    fn px(self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    // Commit the background, outline and text together. Native controls
    // can receive synchronous paint requests during a focus or theme change.
    unsafe fn paint_control(&self, h: HWND, id: usize, dc: HDC) {
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        let mem = CreateCompatibleDC(dc);
        let bitmap = CreateCompatibleBitmap(dc, r.right, r.bottom);
        let mut painted = false;
        if !mem.is_null() && !bitmap.is_null() {
            let old = SelectObject(mem, bitmap);
            if !old.is_null() {
                self.control(h, id, mem, r);
                painted = BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY) != 0;
                SelectObject(mem, old);
            }
        }
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        if !mem.is_null() {
            DeleteDC(mem);
        }
        if !painted {
            let saved = SaveDC(dc);
            self.control(h, id, dc, r);
            RestoreDC(dc, saved);
        }
    }
    unsafe fn control(&self, h: HWND, id: usize, dc: HDC, mut r: RECT) {
        let t = self.theme;
        let p = |v| self.px(v);
        let mid = r.bottom / 2;
        SetBkMode(dc, TRANSPARENT as i32);
        let surface = if matches!(id, SEARCH | CLEAR | FILTERS | NAV..=NAV_LAST) {
            t.panel
        } else {
            t.bg
        };
        fill(dc, r, surface);
        if id == SEARCH {
            r.left += p(3);
            if r.right > p(212) {
                let key = rect(r.right - p(48), p(1), r.right - p(1), r.bottom - p(1));
                rounded(dc, key, p(8), t.bg, t.line);
                draw(dc, "Ctrl+F", key, self.fonts[2], t.muted, DT_CENTER);
                r.right -= p(55);
            }
            let hint = if let Some(hint) = self.panel_hint {
                hint
            } else if r.right - r.left > p(169) {
                "Search name, PID or filter"
            } else {
                "Name or PID"
            };
            draw(dc, hint, r, self.fonts[0], t.muted, DT_LEFT);
            return;
        }
        if id == theme::HEADER {
            fill(dc, r, t.line);
            for (i, col) in self.columns.iter().enumerate() {
                let label = if self.review {
                    exits::HEADERS[col]
                } else {
                    HEADINGS[col]
                };
                let mut b = RECT::default();
                send(h, HDM_GETITEMRECT, i, ptr(&mut b));
                let sorted = col == self.sort;
                let ink = if sorted { t.teal } else { t.muted };
                let offset = if sorted { p(15) } else { 0 };
                let area = rect(b.left + p(10), b.top, b.right - p(10) - offset, b.bottom);
                draw(
                    dc,
                    label,
                    area,
                    self.fonts[2],
                    ink,
                    if i == 0 { DT_LEFT } else { DT_RIGHT },
                );
                if sorted && b.right - b.left >= p(22) {
                    let x = b.right - p(13);
                    let dy = if self.desc { p(2) } else { -p(2) };
                    stroke(
                        dc,
                        ink,
                        p(2),
                        &[
                            POINT {
                                x: x - p(4),
                                y: mid - dy,
                            },
                            POINT { x, y: mid + dy },
                            POINT {
                                x: x + p(4),
                                y: mid - dy,
                            },
                        ],
                    );
                }
            }
            return;
        }
        let enabled = IsWindowEnabled(h) != 0;
        let focus = GetFocus() == h;
        let pressed = id != RATE && send(h, BM_GETSTATE, 0, 0) & BST_PUSHED as isize != 0;
        let checked = id != RATE && send(h, BM_GETCHECK, 0, 0) != 0;
        let caption;
        let label = if (NAV_FIRST..=NAV_LAST).contains(&id) {
            navigation::ITEMS[id - NAV_FIRST].0
        } else if id == RATE {
            RATES
                .get(send(h, CB_GETCURSEL, 0, 0) as usize)
                .copied()
                .unwrap_or(RATES[0])
        } else {
            caption = text(h).replace('&', "");
            &caption
        };
        let tab = matches!(id, LIST | TREE | APPS);
        let hover = enabled && HOT.get() == h;
        let ink = if !enabled {
            mix(t.bg, t.muted, 70)
        } else if hover && id == DETAILS {
            t.danger
        } else if checked || matches!(id, COPY | LOCATION | ACTIONS) {
            t.teal
        } else if hover || focus {
            t.text
        } else {
            t.muted
        };
        let base = if pressed {
            mix(surface, ink, 17)
        } else if hover {
            mix(surface, ink, 9)
        } else {
            surface
        };
        let selected = checked && (tab || (NAV_FIRST..=NAV_LAST).contains(&id));
        if t.contrast && (NAV..=NAV_LAST).contains(&id) {
            let (bg, fg) = if selected || pressed {
                (t.selected, t.on_accent)
            } else {
                (t.bg, t.text)
            };
            fill(dc, r, bg);
            if id == NAV || r.right < p(52) {
                let icon = if id == NAV {
                    "\u{e700}"
                } else {
                    navigation::ITEMS[id - NAV_FIRST].1
                };
                draw(dc, icon, r, self.fonts[4], fg, DT_CENTER);
            } else {
                draw(dc, label, r, self.fonts[2], fg, DT_CENTER);
            }
            if focus {
                DrawFocusRect(dc, &r);
            }
            return;
        }
        if hover || focus || pressed || selected {
            let paint = if selected {
                mix(surface, t.teal, if hover { 23 } else { 14 })
            } else {
                base
            };
            rounded(dc, r, p(14), paint, if focus { t.teal } else { paint });
        }
        if id == NAV {
            draw(dc, "\u{e700}", r, self.fonts[4], t.text, DT_CENTER);
            return;
        }
        if (NAV_FIRST..=NAV_LAST).contains(&id) || id == THREADS {
            let glyph = if id == THREADS {
                "\u{e9d9}"
            } else {
                navigation::ITEMS[id - NAV_FIRST].1
            };
            let icon_ink = if !enabled {
                ink
            } else if id == NAV_FIRST + 1 {
                t.amber
            } else if selected || id == THREADS {
                t.teal
            } else {
                ink
            };
            if r.right < p(52) {
                draw(dc, glyph, r, self.fonts[4], icon_ink, DT_CENTER);
                return;
            }
            draw(
                dc,
                glyph,
                rect(p(3), 0, p(37), r.bottom),
                self.fonts[4],
                icon_ink,
                DT_CENTER,
            );
            if id == PINNED && self.pins > 0 {
                let badge = rect(r.right - p(48), mid - p(11), r.right - p(7), mid + p(11));
                let tint = mix(surface, t.teal, 16);
                rounded(dc, badge, p(18), tint, tint);
                draw(
                    dc,
                    &self.pins.to_string(),
                    badge,
                    self.fonts[2],
                    t.teal,
                    DT_CENTER,
                );
                r.right = badge.left - p(3);
            }
            r.left = p(38);
            draw(
                dc,
                label,
                r,
                self.fonts[if selected || id == THREADS { 2 } else { 0 }],
                if selected {
                    t.teal
                } else if enabled {
                    t.text
                } else {
                    ink
                },
                DT_LEFT,
            );
            return;
        }
        let point = |x, y| POINT {
            x: p(x),
            y: mid + p(y + 10) - p(10),
        };
        let line = |x, y, xx, yy| stroke(dc, ink, p(2), &[point(x, y), point(xx, yy)]);
        let tile = |x, y, size| {
            let a = point(x, y);
            rounded(
                dc,
                rect(a.x, a.y, a.x + p(size), a.y + p(size)),
                p(3),
                ink,
                ink,
            );
        };
        if tab {
            match id {
                LIST => {
                    for y in [-5, 0, 5] {
                        tile(12, y - 1, 3);
                        line(18, y, 26, y);
                    }
                }
                TREE => {
                    line(14, -5, 14, 5);
                    line(14, -2, 23, -2);
                    line(14, 5, 23, 5);
                    for (x, y) in [(12, -8), (21, -4), (21, 3)] {
                        tile(x, y, 5);
                    }
                }
                _ => {
                    for x in [12, 20] {
                        for y in [-7, 1] {
                            tile(x, y, 6);
                        }
                    }
                }
            }

            r.left = p(35);
            draw(dc, label, r, self.fonts[2], ink, DT_LEFT);
            return;
        }
        match id {
            FILTERS => {
                stroke(
                    dc,
                    ink,
                    p(2),
                    &[
                        point(7, -6),
                        point(23, -6),
                        point(17, 1),
                        point(17, 5),
                        point(13, 7),
                        point(13, 1),
                        point(7, -6),
                    ],
                );
                return;
            }
            BACK => {
                line(9, 0, 22, 0);
                line(9, 0, 15, -6);
                line(9, 0, 15, 6);
                r.left = p(24);
            }
            OPTIONS => {
                for x in [15, 23, 31] {
                    tile(x, -2, 4);
                }
                return;
            }
            DETAILS | CLEAR => {
                let x = if id == DETAILS { 25 } else { 15 };
                line(x - 5, -5, x + 5, 5);
                line(x - 5, 5, x + 5, -5);
                return;
            }
            COPY => {
                rounded(
                    dc,
                    rect(p(9), mid - p(7), p(20), mid + p(4)),
                    p(4),
                    base,
                    ink,
                );
                rounded(
                    dc,
                    rect(p(13), mid - p(3), p(24), mid + p(8)),
                    p(4),
                    base,
                    ink,
                );
                r.left = p(30);
            }
            LOCATION => {
                stroke(
                    dc,
                    ink,
                    p(2),
                    &[
                        point(9, 6),
                        point(9, -6),
                        point(15, -6),
                        point(18, -3),
                        point(24, -3),
                        point(24, 6),
                        point(9, 6),
                    ],
                );
                r.left = p(31);
            }
            RATE | ACTIONS => {
                let x = r.right - p(13);
                let dy = if id == ACTIONS { -p(2) } else { p(2) };
                stroke(
                    dc,
                    ink,
                    p(2),
                    &[
                        POINT {
                            x: x - p(4),
                            y: mid - dy,
                        },
                        POINT { x, y: mid + dy },
                        POINT {
                            x: x + p(4),
                            y: mid - dy,
                        },
                    ],
                );
                r.right -= p(18);
                if id == RATE && (label == RATES[3] || label == RATES[4]) {
                    for x in [9, 15] {
                        fill(dc, rect(p(x), mid - p(6), p(x + 3), mid + p(6)), t.amber);
                    }
                    r.left = p(24);
                } else if id == RATE {
                    let pen = CreatePen(PS_SOLID, p(1), ink);
                    let old = SelectObject(dc, pen);
                    SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
                    Ellipse(dc, p(6), mid - p(7), p(21), mid + p(8));
                    SelectObject(dc, old);
                    DeleteObject(pen);
                    stroke(dc, ink, p(1), &[point(13, -4), point(13, 0), point(17, 2)]);
                    r.left = p(24);
                }
            }
            _ => {}
        }
        draw(dc, label, r, self.fonts[2], ink, DT_CENTER);
    }
}
// Keep the native button, header and combo semantics, including keyboard
// navigation and accessibility. High contrast keeps the rail icons legible.
pub(super) unsafe extern "system" fn control_proc(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    _: usize,
) -> isize {
    if id == theme::HEADER
        && matches!(msg, WM_RBUTTONUP | WM_CONTEXTMENU)
        && STYLE.get().is_some_and(|s| !s.review)
    {
        let coords = if msg == WM_RBUTTONUP {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ClientToScreen(h, &mut pt);
            (pt.x as u16 as isize) | ((pt.y as u16 as isize) << 16)
        } else {
            l
        };
        PostMessageW(GetAncestor(h, GA_ROOT), WM_COMMAND, columns::CHOOSE, coords);
        return 0;
    }
    // Keep text selection, IME, accessibility and caret management native.
    // Only the empty edit needs a theme-aware placeholder.
    if id == SEARCH && (!matches!(msg, WM_PAINT | WM_PRINTCLIENT) || GetWindowTextLengthW(h) != 0) {
        return DefSubclassProc(h, msg, w, l);
    }
    if id != theme::HEADER && msg == WM_MOUSEMOVE && HOT.get() != h {
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: h,
            ..Default::default()
        };
        if TrackMouseEvent(&mut track) != 0 {
            let old = HOT.replace(h);
            if !old.is_null() {
                InvalidateRect(old, null(), 0);
            }
            InvalidateRect(h, null(), 0);
        }
    } else if matches!(msg, WM_MOUSELEAVE | WM_NCDESTROY) && HOT.get() == h {
        HOT.set(null_mut());
        InvalidateRect(h, null(), 0);
    }
    if matches!(msg, WM_PAINT | WM_PRINTCLIENT | WM_ERASEBKGND) {
        if let Some(a) = STYLE
            .get()
            .filter(|s| !s.theme.contrast || (NAV..=NAV_LAST).contains(&id))
        {
            if msg == WM_ERASEBKGND {
                return 1;
            }
            let mut ps = PAINTSTRUCT::default();
            let dc = if msg == WM_PAINT {
                BeginPaint(h, &mut ps)
            } else {
                w as HDC
            };
            a.paint_control(h, id, dc);
            if msg == WM_PAINT {
                EndPaint(h, &ps);
            }
            return 0;
        }
    }
    let result = DefSubclassProc(h, msg, w, l);
    if matches!(
        msg,
        WM_SETFOCUS | WM_KILLFOCUS | BM_SETCHECK | BM_SETSTATE | WM_ENABLE | CB_SETCURSEL
    ) {
        InvalidateRect(h, null(), 0);
    }
    result
}
