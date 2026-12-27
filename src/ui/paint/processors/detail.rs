use super::*;

impl App {
    fn processor_plot(&self) -> RECT {
        let p = |v| self.px(v);
        let w = self.page_width();
        rect(
            p(32) + p(48),
            p(if w >= p(630) { 162 } else { 145 }),
            w - p(32),
            self.height - p(70) - p(31),
        )
    }
    // Outer None is outside a target. A hit on Live clears the marker.
    pub(in crate::ui) fn processor_marker(&self, pt: POINT) -> Option<Option<Instant>> {
        let g = self.system_history()?.processors.as_ref()?;
        if !g.expanded {
            return None;
        }
        let r = self.processor_plot();
        if (r.left..=r.right).contains(&pt.x)
            && (r.top..=r.bottom).contains(&pt.y)
            && r.right > r.left
        {
            return g
                .near((pt.x - r.left) as f64 / (r.right - r.left) as f64)
                .map(Some);
        }
        if g.marker.is_some()
            && (r.right - self.px(62)..=r.right).contains(&pt.x)
            && (r.bottom..self.height - self.px(70)).contains(&pt.y)
        {
            return Some(None);
        }
        None
    }
    fn step_rect(&self, forward: bool) -> RECT {
        let middle = self.page_width() / 2 + self.px(24);
        let x = if forward {
            middle
        } else {
            middle - self.px(96)
        };
        rect(
            x,
            self.height - self.px(98),
            x + self.px(96),
            self.height - self.px(70),
        )
    }
    pub(in crate::ui) fn processor_step(&self, pt: POINT) -> Option<bool> {
        let g = self.system_history()?.processors.as_ref()?;
        if !g.expanded || g.count() < 2 {
            return None;
        }
        [false, true].into_iter().find(|&forward| {
            let r = self.step_rect(forward);
            (r.left..r.right).contains(&pt.x) && (r.top..r.bottom).contains(&pt.y)
        })
    }
}
impl Canvas<'_> {
    pub(super) unsafe fn processor_detail(
        &self,
        g: &History,
        i: usize,
        kernel: bool,
        now: Instant,
        span: f64,
    ) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let wide = w >= p(630);
        let text = |s: &str, bounds: RECT, font: usize, color, align| {
            draw(dc, s, bounds, a.fonts[font], color, align)
        };
        let value = |v: Option<f32>| v.map_or_else(|| "—".into(), |v| format!("{v:.1}%"));
        let marked = g.marker.and_then(|t| g.frames.iter().find(|f| f.0 == t));
        let reading = marked
            .or_else(|| g.frames.back())
            .and_then(|(_, values)| g.load(i, values));
        let bottom = h - p(70);
        rounded(
            dc,
            rect(p(18), p(98), w - p(18), bottom),
            p(16),
            t.panel,
            t.line,
        );
        let x = p(32);
        let plot = a.processor_plot();
        let (left, right, top, base) = (plot.left, plot.right, plot.top, plot.bottom);
        let header = |s: &str, l, r, font, color, align| {
            text(s, rect(l, p(101), r, top - p(4)), font, color, align)
        };
        let col = p(if wide { 146 } else { 118 });
        let end = if kernel { right - col } else { right };
        header(
            &g.description(i),
            x,
            end - col,
            if wide { 1 } else { 2 },
            t.text,
            DT_LEFT,
        );
        header(
            &format!("Total  {}", value(reading.map(|v| v.busy))),
            end - col,
            end,
            2,
            t.teal,
            DT_RIGHT,
        );
        if kernel {
            header(
                &format!("Kernel  {}", value(reading.map(|v| v.kernel))),
                end,
                right,
                2,
                t.amber,
                DT_RIGHT,
            );
        }

        let height = (base - top).max(1);
        for n in 0..=4 {
            let at = top + height * n / 4;
            if n % 2 == 0 {
                text(
                    &format!("{}%", 100 - 25 * n),
                    rect(x, at - p(10), left - p(9), at + p(10)),
                    0,
                    t.muted,
                    DT_RIGHT,
                );
            }
            if n % 2 == 1 {
                self.fill(left, at, right - left, 1, t.line);
            }
        }
        for n in 0..=6 {
            self.fill(left + (right - left) * n / 6, top, 1, height, t.line);
        }
        let samples = g.frames.iter().map(|(at, values)| {
            let v = g.load(i, values);
            (
                *at,
                v.map(|l| f64::from(l.busy)),
                v.map(|l| f64::from(l.kernel)),
            )
        });
        self.history_curve(
            samples.clone(),
            rect(left, top, right, base),
            (now, span),
            100.,
            true,
            t.teal,
        );
        if kernel {
            let mut line = Vec::with_capacity(g.frames.len());
            let flush = |line: &mut Vec<POINT>| {
                if let Some(&end) = line.last() {
                    if line.len() > 1 {
                        stroke(dc, t.amber, p(2), line);
                    }
                    fill(
                        dc,
                        rect(end.x - p(2), end.y - p(2), end.x + p(2), end.y + p(2)),
                        t.amber,
                    );
                    line.clear();
                }
            };
            for (at, _, v) in samples {
                let Some(v) = v else {
                    flush(&mut line);
                    continue;
                };
                let age = now.saturating_duration_since(at).as_secs_f64();
                line.push(POINT {
                    x: right - (age / span * (right - left) as f64).round() as i32,
                    y: base - (v / 100. * height as f64).round() as i32,
                });
            }
            flush(&mut line);
        }
        let axis =
            |s: &str, align| text(s, rect(left, base + p(3), right, bottom), 0, t.muted, align);
        if let Some((at, _)) = marked {
            let at_x = right
                - (now.saturating_duration_since(*at).as_secs_f64() / span * (right - left) as f64)
                    .round() as i32;
            self.fill(at_x, top, 1, height, t.blue);
            if let Some(v) = reading {
                let y = base - (v.busy as f64 / 100. * height as f64).round() as i32;
                rounded(
                    dc,
                    rect(at_x - p(4), y - p(4), at_x + p(5), y + p(5)),
                    p(9),
                    t.blue,
                    t.text,
                );
            }
            text(
                &crate::timing::sample_time(*at),
                rect(left, base + p(3), right, bottom),
                2,
                t.blue,
                DT_LEFT,
            );
            text(
                "Live  ›",
                rect(left, base + p(3), right, bottom),
                2,
                t.teal,
                DT_RIGHT,
            );
        } else {
            axis(&format!("{span:.0} s ago"), DT_LEFT);
            axis("Now", DT_RIGHT);
        }
        if g.count() > 1 {
            text("‹  Previous", a.step_rect(false), 2, t.teal, DT_CENTER);
            text("Next  ›", a.step_rect(true), 2, t.teal, DT_CENTER);
        }
        let (mean, peak) = g.summary(i);
        let step = (w - p(36)) / 3;
        for (j, (caption, reading)) in [
            ("Average", value(mean.map(|v| v as f32))),
            ("Peak", value(peak.map(|(_, v)| v))),
            (
                "Peak at",
                peak.map_or_else(|| "—".into(), |(at, _)| crate::timing::sample_time(at)),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let l = p(18) + j as i32 * step;
            if j > 0 {
                self.fill(l, h - p(56), 1, p(42), t.line);
            }
            text(
                caption,
                rect(l, h - p(65), l + step, h - p(38)),
                0,
                t.muted,
                DT_CENTER,
            );
            text(
                &reading,
                rect(l, h - p(40), l + step, h - p(8)),
                3,
                t.text,
                DT_CENTER,
            );
        }
    }
}
