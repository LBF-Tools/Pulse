use super::*;
use crate::ui::threads::Inspector;

impl Canvas<'_> {
    pub(super) unsafe fn thread_view(&self, v: &Inspector) {
        let a = self.a;
        let (w, h, t, dc) = (a.width, a.height, a.theme, self.dc);
        let p = |i| a.px(i);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        self.perf_header(&format!("{}     ·     PID {}", v.name, v.key.pid));
        text(
            "Threads and waits",
            p(20),
            w - p(163),
            p(50),
            p(102),
            1,
            t.text,
            DT_LEFT,
        );
        let button = |label: &str, l, r, y, color| {
            rounded(dc, rect(l, y, r, y + p(34)), p(12), t.panel, t.edge);
            text(label, l, r, y, y + p(34), 2, color, DT_CENTER);
        };
        button("Refresh    F5", w - p(150), w - p(18), p(60), t.teal);
        let scan = match &v.result {
            Some(Ok(s)) => s,
            other => {
                let (s, c) = match other {
                    Some(Err(e)) => (*e, t.amber),
                    _ => ("Checking threads and wait chains…", t.muted),
                };
                text(s, p(24), w - p(24), p(108), h - p(50), 0, c, DT_CENTER);
                return;
            }
        };
        let blocked = scan.rows.iter().filter(|r| r.wait.blocked).count();
        let cycles = scan.rows.iter().filter(|r| r.wait.cycle).count();
        let unknown = scan
            .rows
            .iter()
            .filter(|r| r.wait.partial || r.wait.steps.is_empty())
            .count()
            + scan.total
            - scan.rows.len();
        let summary=format!("{} of {} checked     ·     {blocked} waiting     ·     {cycles} in cycles     ·     {unknown} incomplete",scan.rows.len(),scan.total);
        text(
            &summary,
            p(22),
            w - p(178),
            p(102),
            p(145),
            2,
            if cycles > 0 {
                t.danger
            } else if unknown > 0 {
                t.amber
            } else {
                t.muted
            },
            DT_LEFT,
        );
        button(
            if v.waiting {
                "Show all threads"
            } else {
                "Waiting only"
            },
            w - p(175),
            w - p(18),
            p(106),
            if v.waiting { t.teal } else { t.text },
        );
        let col = [p(30), p(117), w - p(410), w - p(308), w - p(160), w - p(27)];
        rounded(
            dc,
            rect(p(18), p(150), w - p(18), p(185)),
            p(12),
            t.panel,
            t.line,
        );
        let cell = |i: usize, s: &str, y, b, font, c| {
            text(
                s,
                col[i],
                col[i + 1] - p(6),
                y,
                b,
                font,
                c,
                if i == 2 || i == 3 { DT_RIGHT } else { DT_LEFT },
            );
        };
        for (i, s) in [
            "Thread ID",
            "Thread or resource",
            "Base priority",
            "Total CPU time",
            "     Wait status",
        ]
        .iter()
        .enumerate()
        {
            cell(i, s, p(150), p(185), 2, t.muted);
        }
        let size = a.thread_page();
        let start = v.selected / size * size;
        for (n, &i) in v.order.iter().skip(start).take(size).enumerate() {
            let r = &scan.rows[i];
            let y = p(187) + n as i32 * p(35);
            let b = y + p(35);
            let selected = start + n == v.selected;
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
            let fg = if high { t.on_accent } else { t.text };
            let role = if r.hung {
                "Unresponsive window"
            } else if r.window {
                "Window thread"
            } else if let Some(resource) = r.wait.steps.get(1) {
                resource
            } else if !r.title.is_empty() {
                &r.title
            } else {
                "—"
            };
            cell(0, &r.id.to_string(), y, b, 0, fg);
            cell(1, role, y, b, 0, if r.hung && !high { t.amber } else { fg });
            cell(2, &r.priority.to_string(), y, b, 0, fg);
            let ms = r.cpu.unwrap_or_default() / 10000;
            cell(
                3,
                &format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000),
                y,
                b,
                0,
                fg,
            );
            let ink = if high {
                fg
            } else if r.wait.cycle {
                t.danger
            } else if r.wait.blocked {
                t.amber
            } else if r.wait.partial || r.wait.steps.is_empty() {
                t.muted
            } else {
                t.teal
            };
            text(
                r.wait.status(),
                col[4] + p(14),
                col[5],
                y,
                b,
                2,
                ink,
                DT_LEFT,
            );
        }
        let y = h - p(123);
        if let Some(r) = v.current() {
            rounded(
                dc,
                rect(p(18), y, w - p(18), h - p(39)),
                p(12),
                t.panel,
                t.line,
            );
            let steps = &r.wait.steps;
            let end = (v.offset + 3).min(steps.len());
            let mut chain = if steps.is_empty() {
                format!("Thread {}    ·    Wait chain unavailable", r.id)
            } else {
                steps[v.offset..end].join("    →    ")
            };
            if v.offset > 0 {
                chain.insert_str(0, "…   ");
            }
            if end < steps.len() {
                chain.push_str("   …");
            }
            text(
                &chain,
                p(30),
                w - p(122),
                y + p(5),
                y + p(43),
                3,
                t.text,
                DT_LEFT,
            );
            if steps.len() > 3 {
                text(
                    "‹",
                    w - p(114),
                    w - p(65),
                    y + p(5),
                    y + p(43),
                    1,
                    if v.offset == 0 { t.muted } else { t.teal },
                    DT_CENTER,
                );
                text(
                    "›",
                    w - p(65),
                    w - p(20),
                    y + p(5),
                    y + p(43),
                    1,
                    if end == steps.len() { t.muted } else { t.teal },
                    DT_CENTER,
                );
            }
            let (hint, ink) = if r.wait.cycle {
                (
                    "Windows detected a circular wait. Refresh to see whether it persists.",
                    t.danger,
                )
            } else if steps.is_empty() || r.wait.partial {
                (
                    "Windows could not resolve the entire chain. Access may be limited.",
                    t.amber,
                )
            } else if r.wait.blocked && steps.len() == 1 {
                (
                    "Windows reports a wait but did not identify a resource or owner.",
                    t.muted,
                )
            } else if r.wait.blocked {
                (
                    "Waiting can be normal. Refresh to see if the same dependency persists.",
                    t.muted,
                )
            } else {
                (
                    "No supported wait was found. A busy thread can still be unresponsive.",
                    t.muted,
                )
            };
            text(
                hint,
                p(30),
                w - p(30),
                y + p(43),
                y + p(75),
                0,
                ink,
                DT_LEFT,
            );
        } else {
            text(
                "No confirmed waits in this snapshot. Choose Show all threads to return.",
                p(20),
                w - p(20),
                p(187),
                y,
                0,
                t.muted,
                DT_CENTER,
            );
        }
        text(
            &format!(
                "Snapshot    ·    {}    ·    Space to filter    ·    ← → chain steps",
                scan.at
            ),
            p(20),
            w - p(138),
            h - p(39),
            h,
            2,
            t.muted,
            DT_LEFT,
        );
        text(
            &format!(
                "{} of {}",
                (v.selected + 1).min(v.order.len()),
                v.order.len()
            ),
            w - p(130),
            w - p(22),
            h - p(39),
            h,
            2,
            t.muted,
            DT_RIGHT,
        );
    }
}
