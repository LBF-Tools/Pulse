use super::*;
use crate::watch::group::Track;

fn chart_offset(age: std::time::Duration, width: i32) -> i32 {
    (age.as_secs_f64() * width as f64 / 60.).round() as i32
}

impl App {
    // Share the rounded boundaries between invalidation and painting.
    pub(in crate::ui) fn watch_row(&self, index: usize, count: usize) -> RECT {
        let top = self.px(78);
        let height = self.height - self.px(46) - top;
        let edge = |i: usize| top + height * i as i32 / count as i32;
        rect(self.nav_width(), edge(index), self.width, edge(index + 1))
    }

    pub(in crate::ui) fn watch_chart_width(&self) -> i32 {
        if self.page_width() >= self.px(570) {
            self.px(94) - self.px(23)
        } else {
            0
        }
    }
}

// A flat zero line with the same endpoints has identical pixels. Never skip
// a missing baseline, moving peak, gap, exit or change to a live total.
pub(in crate::ui) fn idle_frame(t: &Track, width: i32) -> Option<(u64, u64, Option<u32>, i32)> {
    let points = &t.history.points;
    let (r, value) = points.last()?;
    if t.stopped.is_some() || *value != Some(0.) {
        return None;
    }
    let span = if width > 0 {
        if points.iter().any(|(_, v)| *v != Some(0.)) {
            return None;
        }
        chart_offset(r.at.saturating_duration_since(points.first()?.0.at), width)
    } else {
        0
    };
    Some((r.working, r.private, r.handles, span))
}

impl Canvas<'_> {
    pub(super) unsafe fn watchlist(&self, tracks: &[Track], screen: HDC) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let live = tracks
            .iter()
            .filter(|r| r.stopped.is_none() && !r.history.points.is_empty())
            .count();
        let starting = tracks
            .iter()
            .any(|r| r.stopped.is_none() && r.history.points.is_empty());
        let status = if starting {
            "Sampling…".into()
        } else if live == 0 {
            "Stopped".into()
        } else {
            format!("{live} of {} live  ·  1 s", tracks.len())
        };
        draw(
            dc,
            "Watchlist",
            rect(p(132), p(4), w - p(224), p(43)),
            a.fonts[3],
            t.text,
            DT_LEFT,
        );
        draw(
            dc,
            &status,
            rect(w - p(222), p(4), w - p(80), p(43)),
            a.fonts[2],
            if live == tracks.len() {
                t.teal
            } else {
                t.amber
            },
            DT_RIGHT,
        );
        self.fill(p(16), p(47), w - p(32), 1, t.line);
        let handles = w >= p(660);
        let plot_width = a.watch_chart_width();
        let graph = if plot_width > 0 { p(94) } else { 0 };
        let edge = w - p(22);
        let private = edge - if handles { p(78) } else { 0 };
        let working = private - p(108);
        let cpu = working - p(112) - graph;
        let name = cpu - p(66);
        let label = |s: &str, x: i32, r: i32, align| {
            draw(dc, s, rect(x, p(48), r, p(78)), a.fonts[2], t.muted, align)
        };
        label("Process", p(22), name, DT_LEFT);
        label("CPU", name, cpu, DT_RIGHT);
        if graph > 0 {
            label("60 s", cpu + p(12), cpu + graph, DT_CENTER);
        }
        label("Working set", cpu + graph, working, DT_RIGHT);
        label("Private", working, private, DT_RIGHT);
        if handles {
            label("Handles", private, edge, DT_RIGHT);
        }
        let bottom = h - p(46);
        let mut total = Some(0.0);
        let mut memory = 0u64;
        let mut points = Vec::with_capacity(64);
        let mib = |b: u64| format!("{:.1} MiB", b as f64 / 1048576.);
        for (i, row) in tracks.iter().enumerate() {
            // Totals include every live row, even when only one row is dirty.
            let current = row.history.points.last().filter(|_| row.stopped.is_none());
            if let Some((r, value)) = current {
                memory = memory.saturating_add(r.working);
                total = total.zip(*value).map(|(a, b)| a + b);
            }
            let area = a.watch_row(i, tracks.len());
            // The screen DC has the exact update region. The offscreen bitmap
            // can span unchanged rows between a moving chart and the footer.
            if RectVisible(screen, &area) == 0 {
                continue;
            }
            let (y, end) = (area.top, area.bottom);
            let mid = (y + end) / 2;
            let surface = if i % 2 == 0 { t.panel } else { t.alt };
            fill(dc, rect(p(10), y, w - p(10), end), surface);
            let ink = if row.stopped.is_some() {
                t.muted
            } else {
                t.text
            };
            draw(
                dc,
                &row.name,
                rect(p(22), mid - p(19), name, mid + p(1)),
                a.fonts[2],
                ink,
                DT_LEFT,
            );
            draw(
                dc,
                &format!("PID {}", row.key.pid),
                rect(p(22), mid, name, mid + p(19)),
                a.fonts[0],
                t.muted,
                DT_LEFT,
            );
            let Some((r, value)) = current else {
                draw(
                    dc,
                    row.stopped.unwrap_or("Sampling…"),
                    rect(name + p(4), y, edge, end),
                    a.fonts[0],
                    t.muted,
                    DT_RIGHT,
                );
                continue;
            };
            let cell = |s: &str, x: i32, right: i32, c| {
                draw(
                    dc,
                    s,
                    rect(x + p(3), y, right, end),
                    a.fonts[0],
                    c,
                    DT_RIGHT,
                )
            };
            cell(
                &value.map_or_else(|| "—".into(), |v| format!("{v:.1}%")),
                name,
                cpu,
                t.teal,
            );
            cell(&mib(r.working), cpu + graph, working, t.text);
            cell(&mib(r.private), working, private, t.text);
            if handles {
                cell(
                    &r.handles.map_or_else(|| "—".into(), |v| v.to_string()),
                    private,
                    edge,
                    t.text,
                );
            }
            if graph > 0 {
                let left = cpu + p(16);
                let width = plot_width;
                let base = mid + p(11);
                self.fill(left, base, width, 1, t.line);
                for (s, v) in &row.history.points {
                    if let Some(v) = v {
                        let age = r.at.saturating_duration_since(s.at);
                        points.push(POINT {
                            x: left + width - chart_offset(age, width),
                            y: base - (v * p(22) as f64 / 100.).round() as i32,
                        });
                    } else {
                        self.plot(&mut points, base, t.teal, surface);
                    }
                }
                self.plot(&mut points, base, t.teal, surface);
            }
        }
        let summary = if live > 0 {
            let cpu = total.map_or_else(|| "—".into(), |v| format!("{v:.1}%"));
            format!(
                "Live total     {cpu} CPU    ·    {} working set",
                mib(memory)
            )
        } else if starting {
            "Waiting for the first sample…".into()
        } else {
            "No live processes    ·    Esc to return to Processes".into()
        };
        draw(
            dc,
            &summary,
            rect(p(22), bottom, w - p(22), h),
            a.fonts[2],
            t.text,
            DT_LEFT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn idle_watch_requires_matching_endpoints_and_current_readings() {
        let mut t = Track::bind(std::process::id());
        let mut sample = crate::watch::read(t.key).unwrap();
        let start = sample.at;
        for i in 0..60 {
            sample.at = start + Duration::from_secs(i);
            t.history.push(sample);
            // The first sample has no CPU baseline and remains in the graph.
            assert!(idle_frame(&t, 71).is_none());
        }
        sample.at += Duration::from_secs(1);
        t.history.push(sample);
        let full = idle_frame(&t, 71).unwrap();
        sample.at += Duration::from_secs(1);
        t.history.push(sample);
        assert_eq!(idle_frame(&t, 71), Some(full));
        sample.at += Duration::from_millis(900);
        sample.private += 4096;
        t.history.push(sample);
        let changed = idle_frame(&t, 71).unwrap();
        assert_ne!(changed.1, full.1);
        assert_ne!(changed.3, full.3);
        sample.at += Duration::from_secs(1);
        sample.ticks += 1000;
        t.history.push(sample);
        assert!(idle_frame(&t, 71).is_none());
        sample.at += Duration::from_secs(1);
        t.history.push(sample);
        assert!(idle_frame(&t, 71).is_none());
        assert!(idle_frame(&t, 0).is_some());
        sample.at += Duration::from_secs(5);
        t.history.push(sample);
        assert!(idle_frame(&t, 0).is_none());
        sample.at += Duration::from_secs(1);
        t.history.push(sample);
        t.stopped = Some("gone");
        assert!(idle_frame(&t, 0).is_none());
    }
}
