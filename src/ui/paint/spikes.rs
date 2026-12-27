use super::*;

impl Canvas<'_> {
    pub(super) unsafe fn cpu_history(&self) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let (rows, step) = a.spike_layout();
        fill(dc, rect(0, 0, w, h), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |s: &str, l, r, y, b, font: usize, color, align| {
            draw(dc, s, rect(l, y, r, b), a.fonts[font], color, align)
        };
        self.fill(p(18), p(47), w - p(36), 1, t.line);
        let Some(idx) = a.spike_index() else {
            text(
                "CPU history",
                p(20),
                w - p(20),
                p(54),
                p(96),
                1,
                t.text,
                DT_LEFT,
            );
            text(
                "Waiting for CPU readings…",
                0,
                w,
                p(100),
                h,
                0,
                t.muted,
                DT_CENTER,
            );
            return;
        };
        let (at, load, _) = a.history[idx];
        let now = a.history.last().unwrap().0;
        let span = now
            .saturating_duration_since(a.history[0].0)
            .as_secs_f64()
            .clamp(5., 60.);
        let age = now.saturating_duration_since(at).as_secs_f64();
        let live = a.cursor().is_none();
        let status = if a.stale() {
            "Waiting for fresh data".to_string()
        } else {
            format!(
                "Last {span:.0} s   ·   {} s refresh",
                a.interval().as_secs()
            )
        };
        text(
            &status,
            p(138),
            w - p(78),
            p(9),
            p(39),
            2,
            t.muted,
            DT_RIGHT,
        );
        text(
            "CPU history",
            p(19),
            p(180),
            p(53),
            p(96),
            1,
            t.text,
            DT_LEFT,
        );
        let value = load.map_or_else(|| "—".into(), |v| format!("{v:.1}%"));
        text(&value, p(184), p(267), p(54), p(98), 3, t.teal, DT_LEFT);
        let when = if age < 0.05 {
            "Latest sample".into()
        } else {
            format!("{age:.1} s earlier")
        };
        text(&when, p(264), w - p(254), p(55), p(98), 0, t.muted, DT_LEFT);
        let peak = a
            .spike_peak()
            .and_then(|p| p.1)
            .map_or_else(|| "Peak  —".into(), |v| format!("Peak  {v:.1}%"));
        text(
            &peak,
            w - p(250),
            w - p(106),
            p(56),
            p(96),
            2,
            t.teal,
            DT_CENTER,
        );
        let bg = if live { t.teal } else { t.panel };
        rounded(
            dc,
            rect(w - p(98), p(62), w - p(18), p(91)),
            p(26),
            bg,
            if live { bg } else { t.edge },
        );
        text(
            "Live",
            w - p(98),
            w - p(18),
            p(62),
            p(91),
            2,
            if live { t.bg } else { t.text },
            DT_CENTER,
        );

        let (left, right, top, base) = (p(38), w - p(38), p(117), rows - p(105));
        rounded(
            dc,
            rect(p(18), p(102), w - p(18), rows - p(73)),
            p(14),
            t.panel,
            t.line,
        );
        let x = |stamp: Instant| {
            right
                - (now.saturating_duration_since(stamp).as_secs_f64() / span
                    * (right - left) as f64)
                    .round() as i32
        };
        let scale = a.history.iter().filter_map(|s| s.1).fold(0., f64::max);
        let max = [10., 25., 50., 100.]
            .into_iter()
            .find(|&n| n >= scale)
            .unwrap_or(100.);
        let y = |v: f64| base - ((base - top) as f64 * v.clamp(0., max) / max).round() as i32;
        for i in 0..=4 {
            let line = top + (base - top) * i / 4;
            if base - top >= p(70) || i % 2 == 0 {
                self.fill(left, line, right - left, 1, t.line);
            }
        }
        let mut line = Vec::with_capacity(a.history.len() + 2);
        for &(stamp, value, _) in &a.history {
            if let Some(v) = value {
                line.push(POINT {
                    x: x(stamp),
                    y: y(v),
                });
            } else {
                self.plot(&mut line, base, t.teal, t.panel);
            }
        }
        self.plot(&mut line, base, t.teal, t.panel);
        for &(stamp, value, _) in &a.history {
            if value.is_some() && a.spikes.get(stamp).is_some() {
                self.fill(x(stamp) - p(1), base + p(4), p(2), p(3), t.muted);
            }
        }
        let sx = x(at);
        self.fill(sx, top, p(1), base - top + p(7), t.blue);
        if let Some(v) = load {
            let sy = y(v);
            rounded(
                dc,
                rect(sx - p(5), sy - p(5), sx + p(6), sy + p(6)),
                p(11),
                t.blue,
                t.bg,
            );
        }
        text(
            &format!("−{span:.0} s"),
            left,
            left + p(86),
            base + p(7),
            base + p(31),
            2,
            t.muted,
            DT_LEFT,
        );
        text(
            &format!("Ticks mark process scans  ·  0–{max:.0}% scale"),
            left + p(90),
            right - p(90),
            base + p(7),
            base + p(31),
            2,
            t.muted,
            DT_CENTER,
        );
        text(
            "Latest",
            right - p(80),
            right,
            base + p(7),
            base + p(31),
            2,
            t.muted,
            DT_RIGHT,
        );

        let frame = a.spike_frame();
        let subtitle = match frame {
            None => "System reading only".to_string(),
            Some(f) => f.interval.map_or_else(
                || "Baseline reading".into(),
                |dt| format!("Top processes   ·   {:.2} s average", dt.as_secs_f64()),
            ),
        };
        text(
            &subtitle,
            p(20),
            w - p(185),
            rows - p(71),
            rows - p(31),
            3,
            t.text,
            DT_LEFT,
        );
        text(
            "All processes",
            w - p(180),
            w - p(24),
            rows - p(71),
            rows - p(31),
            2,
            t.muted,
            DT_RIGHT,
        );
        let pid = w - p(479);
        for (caption, l, r, align) in [
            ("Process name", p(56), pid - p(8), DT_LEFT),
            ("PID", pid, pid + p(74), DT_RIGHT),
            ("CPU", pid + p(88), w - p(300), DT_RIGHT),
            ("Working set", w - p(284), w - p(163), DT_RIGHT),
            ("Live process", w - p(150), w - p(30), DT_RIGHT),
        ] {
            text(caption, l, r, rows - p(31), rows - p(2), 2, t.muted, align);
        }
        self.fill(p(18), rows - 1, w - p(36), 1, t.line);
        if let Some(f) = frame.filter(|s| !s.top.is_empty()) {
            for (i, item) in f.top.iter().enumerate() {
                let u = rows + step * i as i32;
                let b = u + step;
                if i % 2 == 0 {
                    self.fill(p(18), u, w - p(36), step, t.panel);
                }
                text(
                    &(i + 1).to_string(),
                    p(30),
                    p(50),
                    u,
                    b,
                    2,
                    t.muted,
                    DT_LEFT,
                );
                text(&item.name, p(56), pid - p(10), u, b, 0, t.text, DT_LEFT);
                text(
                    &item.key.pid.to_string(),
                    pid,
                    pid + p(74),
                    u,
                    b,
                    0,
                    t.muted,
                    DT_RIGHT,
                );
                let cpu = if item.cpu < 0.05 {
                    "<0.1%".into()
                } else {
                    format!("{:.1}%", item.cpu)
                };
                if !t.contrast {
                    let end = w - p(300);
                    let bar = (p(77) as f64 * item.cpu / 100.).round() as i32;
                    let level = (u + b) / 2 + p(11);
                    self.fill(end - p(77), level, p(77), p(2), t.line);
                    self.fill(end - bar.max(1), level, bar.max(1), p(2), t.teal);
                }
                text(&cpu, pid + p(88), w - p(300), u, b, 2, t.teal, DT_RIGHT);
                let mem = item
                    .memory
                    .map_or_else(|| "—".into(), |b| format!("{:.1} MiB", b as f64 / 1048576.));
                text(&mem, w - p(284), w - p(163), u, b, 0, t.text, DT_RIGHT);
                let (label, color) = if a.is_live_key(item.key) {
                    ("Show in tree  ›", t.blue)
                } else {
                    ("Unavailable", t.muted)
                };
                text(label, w - p(150), w - p(30), u, b, 2, color, DT_RIGHT);
            }
        } else {
            let msg = match frame {
                None => {
                    "No process scan at this point. Select a tick on the chart to see a full scan."
                }
                Some(f) if f.interval.is_none() => {
                    "A second scan is needed to calculate process CPU usage."
                }
                _ => "No measurable process CPU activity in this interval.",
            };
            text(
                msg,
                p(22),
                w - p(22),
                rows,
                h - p(44),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        self.fill(p(18), h - p(42), w - p(36), 1, t.line);
        text(
            "←  →   Step       Home   Peak       End   Live       1–5   Show in tree",
            p(20),
            w - p(130),
            h - p(42),
            h,
            2,
            t.muted,
            DT_LEFT,
        );
        text(
            "F6   Navigation",
            w - p(126),
            w - p(20),
            h - p(42),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
