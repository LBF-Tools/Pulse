use super::*;
use crate::{
    actions::scheduling::LEVELS,
    ui::performance::{Gpu, Scheduling},
};

fn cpu_list(mut mask: usize, allowed: usize) -> String {
    if mask == allowed {
        return format!("All {} CPUs", mask.count_ones());
    }
    let count = mask.count_ones();
    let mut list = String::new();
    while mask != 0 {
        let start = mask.trailing_zeros();
        let end = start + (mask >> start).trailing_ones() - 1;
        if !list.is_empty() {
            list.push_str(", ");
        }
        list.push_str(&start.to_string());
        if end > start {
            list.push_str(&format!("–{end}"));
        }
        if list.len() > 24 {
            return format!("{count} CPUs");
        }
        mask &= usize::MAX.checked_shl(end + 1).unwrap_or_default();
    }
    format!("CPU {list}")
}
#[cfg(test)]
#[test]
fn affinity_summary_handles_top_bit_and_ranges() {
    assert_eq!(cpu_list(1, 7), "CPU 0");
    assert_eq!(cpu_list(7, 7), "All 3 CPUs");
    assert_eq!(cpu_list(usize::MAX - 2, usize::MAX), "CPU 0, 2–63");
}
fn memory(value: u64) -> String {
    if value >= 1 << 30 {
        format!("{:.2} GiB", value as f64 / 1073741824.)
    } else {
        format!("{:.0} MiB", value as f64 / 1048576.)
    }
}
fn percent(rate: Option<f64>) -> String {
    rate.map_or_else(|| "—".into(), |v| format!("{v:.1}%"))
}

impl Canvas<'_> {
    pub(super) unsafe fn perf_header(&self, status: &str) {
        let a = self.a;
        let (w, t, dc) = (a.page_width(), a.theme, self.dc);
        let p = |v| a.px(v);
        fill(dc, rect(0, 0, w, a.height), t.bg);
        SetBkMode(dc, TRANSPARENT as i32);
        draw(
            dc,
            status,
            rect(p(145), p(9), w - p(77), p(39)),
            a.fonts[2],
            t.teal,
            DT_RIGHT,
        );
        self.fill(p(18), p(47), w - p(36), 1, t.line);
    }
    unsafe fn meter(&self, x: i32, y: i32, width: i32, usage: Option<f64>, color: u32) {
        let t = self.a.theme;
        let h = self.a.px(5);
        self.fill(x, y, width, h, t.edge);
        if let Some(value) = usage {
            self.fill(
                x,
                y,
                (width as f64 * value.clamp(0., 1.)).round() as i32,
                h,
                color,
            );
        }
    }
    pub(super) unsafe fn gpu_view(&self, g: &Gpu) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        if let Some(err) = g.error {
            self.perf_header("Process GPU");
            text(err, p(19), w - p(19), p(48), h, 0, t.amber, DT_CENTER);
            return;
        }
        let Some(adapter) = g.current() else {
            self.perf_header("GPU monitor");
            text(
                if g.pending.is_some() {
                    "Looking for graphics adapters…"
                } else {
                    "No supported hardware GPU found. Press F5 to rescan."
                },
                p(18),
                w - p(18),
                p(62),
                h,
                0,
                t.muted,
                DT_CENTER,
            );
            return;
        };
        let latest = g.history.back().and_then(|s| s.1);
        let status = if g.hold {
            "Paused"
        } else if g.rates.is_empty() {
            "Measuring…"
        } else if latest.is_none() {
            "Engine counters unavailable"
        } else {
            "Live   ·   1 s"
        };
        if let Some((key, name)) = &g.target {
            self.perf_header(&format!("PID {}   ·   {status}   ·   {name}", key.pid));
        } else {
            self.perf_header(status);
        }
        let multi = g.adapters.len() > 1;
        text(
            &format!("GPU {}", g.index),
            p(18),
            p(115),
            p(49),
            p(100),
            1,
            t.text,
            DT_LEFT,
        );
        text(
            &adapter.name,
            p(118),
            w - p(if multi { 225 } else { 130 }),
            p(49),
            p(100),
            0,
            t.muted,
            DT_LEFT,
        );
        if multi {
            for (i, s) in ["‹", "›"].iter().enumerate() {
                let x = w - p(220) + i as i32 * p(49);
                text(s, x, x + p(49), p(56), p(93), 1, t.teal, DT_CENTER);
            }
        }
        rounded(
            dc,
            rect(w - p(117), p(57), w - p(18), p(92)),
            p(12),
            t.panel,
            t.edge,
        );
        text(
            if g.hold { "Resume" } else { "Pause" },
            w - p(117),
            w - p(18),
            p(56),
            p(93),
            2,
            t.text,
            DT_CENTER,
        );

        let split = a.gpu_split();
        let mid = w * 56 / 100;
        for (x, r) in [(p(18), mid - p(6)), (mid + p(6), w - p(18))] {
            rounded(dc, rect(x, p(102), r, split), p(16), t.panel, t.line);
        }
        let (left, right) = (p(35), mid - p(24));
        text(
            "Busiest engine",
            left,
            right - p(106),
            p(107),
            p(147),
            2,
            t.text,
            DT_LEFT,
        );
        text(
            &percent(latest),
            right - p(106),
            right,
            p(107),
            p(147),
            1,
            t.teal,
            DT_RIGHT,
        );
        let top = p(152);
        let base = split - p(32);
        for i in 0..=4 {
            self.fill(left, top + (base - top) * i / 4, right - left, 1, t.line);
        }
        for i in 0..=6 {
            self.fill(left + (right - left) * i / 6, top, 1, base - top, t.line);
        }
        let mut points = Vec::with_capacity(g.history.len() + 2);
        if let Some((now, _)) = g.history.back() {
            for &(at, value) in &g.history {
                if let Some(value) = value {
                    points.push(POINT {
                        x: right
                            - ((right - left) as f64 * now.duration_since(at).as_secs_f64() / 60.)
                                .round() as i32,
                        y: base - ((base - top) as f64 * value / 100.).round() as i32,
                    });
                } else {
                    self.plot(&mut points, base, t.teal, t.panel);
                }
            }
            self.plot(&mut points, base, t.teal, t.panel);
        }
        text("60 s", left, right, base, split, 0, t.muted, DT_LEFT);
        text(
            if g.hold { "Paused" } else { "Now" },
            left,
            right,
            base,
            split,
            0,
            t.muted,
            DT_RIGHT,
        );
        let labels = if g.target.is_some() {
            [
                ("Dedicated committed", t.blue),
                ("Shared committed", t.teal),
            ]
        } else {
            [("Dedicated memory", t.blue), ("Shared memory", t.teal)]
        };
        for (i, (label, color)) in labels.into_iter().enumerate() {
            let x = mid + p(23);
            let r = w - p(35);
            let cy = p(102) + (split - p(102)) * (1 + 2 * i as i32) / 4;
            let bytes = g.last.as_ref().and_then(|s| s.bytes).map(|v| v[i]);
            let cap = adapter.capacity.map(|v| v[i]).filter(|&v| v > 0);
            let usage = bytes.zip(cap).map(|(n, c)| n as f64 / c as f64);
            let value = match (bytes, cap) {
                (Some(n), Some(c)) => format!("{}  /  {}", memory(n), memory(c)),
                (Some(n), None) => memory(n),
                _ => "—".into(),
            };
            text(label, x, r, cy - p(32), cy - p(9), 2, t.muted, DT_LEFT);
            text(&value, x, r, cy - p(9), cy + p(16), 2, t.text, DT_LEFT);
            self.meter(x, cy + p(22), r - x, usage, color);
        }
        let size = a.gpu_page_size();
        let pages = adapter.engines.len().div_ceil(size);
        let page = g.page.min(pages - 1);
        text(
            &format!("Engines    ·    {}", adapter.engines.len()),
            p(19),
            w - p(250),
            split,
            split + p(46),
            2,
            t.text,
            DT_LEFT,
        );
        if pages > 1 {
            text(
                &format!("{} of {pages}", page + 1),
                w - p(228),
                w - p(130),
                split,
                split + p(46),
                0,
                t.muted,
                DT_RIGHT,
            );
            for (i, s) in ["‹", "›"].iter().enumerate() {
                let x = w - p(120) + i as i32 * p(51);
                text(s, x, x + p(51), split, split + p(46), 1, t.teal, DT_CENTER);
            }
        }
        for (idx, name) in adapter
            .engines
            .iter()
            .enumerate()
            .skip(page * size)
            .take(size)
        {
            let j = idx % size;
            let y = split + p(46) + (j / 2) as i32 * p(36);
            let x = if j.is_multiple_of(2) {
                p(19)
            } else {
                w / 2 + p(16)
            };
            let r = if j.is_multiple_of(2) {
                w / 2 - p(16)
            } else {
                w - p(19)
            };
            let rate = g.rates.get(idx).copied().flatten();
            text(
                &format!("{idx:02}"),
                x,
                x + p(30),
                y,
                y + p(35),
                0,
                t.muted,
                DT_LEFT,
            );
            text(
                name,
                x + p(33),
                x + p(167),
                y,
                y + p(35),
                0,
                t.text,
                DT_LEFT,
            );
            self.meter(
                x + p(174),
                y + p(15),
                r - x - p(244),
                rate.map(|n| n / 100.),
                t.teal,
            );
            text(
                &percent(rate),
                r - p(65),
                r,
                y,
                y + p(35),
                2,
                if rate.is_some_and(|v| v > 0.) {
                    t.teal
                } else {
                    t.muted
                },
                DT_RIGHT,
            );
        }
        self.fill(p(18), h - p(41), w - p(36), 1, t.line);
        let mut hints = String::from(if g.hold {
            "Space   Resume     ·     F5   Rescan"
        } else {
            "Space   Pause     ·     F5   Rescan"
        });
        if pages > 1 {
            hints.push_str("     ·     PgUp / PgDn   Engines");
        }
        if multi {
            hints.push_str("     ·     ← / →   GPU");
        }
        text(&hints, p(19), w - p(19), h - p(41), h, 0, t.muted, DT_LEFT);
    }

    pub(super) unsafe fn users_view(&self, users: &crate::ui::users::Users) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align);
        };
        let stale = a.stale();
        let size = a.users_size();
        let start = users.first(size);
        let count = users.rows.len();
        let status = if a.error {
            "Process data unavailable".into()
        } else if stale {
            "Waiting for process data…".into()
        } else if users.pending.is_some() && users.names.is_empty() {
            "Reading sessions…".into()
        } else {
            format!(
                "{} sessions   ·   {} processes",
                count,
                users.rows.iter().map(|u| u.count).sum::<usize>()
            )
        };
        self.perf_header(&status);
        text("Users", p(19), p(135), p(51), p(105), 1, t.text, DT_LEFT);
        text(
            "Refresh   F5",
            w - p(136),
            w - p(18),
            p(54),
            p(104),
            2,
            t.teal,
            DT_CENTER,
        );
        let id = w - p(538);
        let state = w - p(466);
        let procs = w - p(344);
        let cpu = w - p(245);
        let mem = w - p(162);
        for (label, x, r, align) in [
            ("Account", p(32), id, DT_LEFT),
            ("ID", id, state - p(18), DT_RIGHT),
            ("State", state, procs, DT_LEFT),
            ("Processes", procs, cpu - p(10), DT_RIGHT),
            ("CPU", cpu, mem - p(10), DT_RIGHT),
            ("Working set", mem, w - p(60), DT_RIGHT),
        ] {
            text(label, x, r, p(110), p(152), 2, t.muted, align);
        }
        self.fill(p(18), p(152), w - p(36), 1, t.line);
        if count == 0 {
            text(
                if users.unknown > 0 {
                    "Session IDs unavailable in compatibility mode."
                } else {
                    "Waiting for session data…"
                },
                p(20),
                w - p(20),
                p(158),
                h - p(60),
                0,
                t.muted,
                DT_CENTER,
            );
        }
        for (i, row) in users.rows.iter().enumerate().skip(start).take(size) {
            let y = p(158) + (i - start) as i32 * p(58);
            let bottom = y + p(54);
            let selected = i == users.selected;
            let ink = |normal| t.selection_ink(selected, normal);
            let bg = if selected { t.selected } else { t.panel };
            rounded(
                dc,
                rect(p(18), y, w - p(18), bottom),
                p(12),
                bg,
                if selected { t.teal } else { t.line },
            );
            let session = users.names.iter().find(|s| s.id == row.id);
            let name = if row.id == 0 {
                "System services"
            } else {
                session
                    .map(|s| s.user.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Account unavailable")
            };
            let label = if row.id == 0 {
                "System"
            } else {
                session.map_or("—", |s| s.state)
            };
            let color = if label == "Active" { t.teal } else { t.muted };
            text(name, p(32), id, y, bottom, 2, ink(t.text), DT_LEFT);
            text(
                &row.id.to_string(),
                id,
                state - p(18),
                y,
                bottom,
                0,
                ink(t.muted),
                DT_RIGHT,
            );
            text(label, state, procs, y, bottom, 2, ink(color), DT_LEFT);
            text(
                &row.count.to_string(),
                procs,
                cpu - p(10),
                y,
                bottom,
                0,
                ink(t.text),
                DT_RIGHT,
            );
            let rate = if row.measured == 0 || stale {
                "—".into()
            } else if row.measured < row.count {
                format!("≥{:.1}%", row.cpu)
            } else {
                format!("{:.1}%", row.cpu)
            };
            text(&rate, cpu, mem - p(10), y, bottom, 2, ink(t.teal), DT_RIGHT);
            let usage = row
                .memory
                .filter(|_| !stale && row.count > 0)
                .map_or_else(|| "—".into(), memory);
            text(&usage, mem, w - p(60), y, bottom, 2, ink(t.blue), DT_RIGHT);
            if row.count > 0 && !stale {
                text(
                    "›",
                    w - p(55),
                    w - p(20),
                    y,
                    bottom,
                    1,
                    ink(t.teal),
                    DT_CENTER,
                );
            }
        }
        self.fill(p(18), h - p(57), w - p(36), 1, t.line);
        if let Some((selected, snapshot)) = users
            .rows
            .get(users.selected)
            .zip(a.view.snap.as_ref())
            .filter(|_| !stale)
        {
            let top = a.user_leaders_y(users);
            for (cpu, index, left, right, accent) in [
                (true, selected.top_cpu, p(18), w / 2 - p(6), t.teal),
                (false, selected.top_memory, w / 2 + p(6), w - p(18), t.blue),
            ] {
                let row = index.and_then(|i| snapshot.rows.get(i));
                let label = if cpu {
                    "Highest CPU"
                } else {
                    "Largest working set"
                };
                let value = row.map_or_else(
                    || "—".into(),
                    |r| {
                        if cpu {
                            percent(r.cpu)
                        } else {
                            r.memory.map_or_else(|| "—".into(), memory)
                        }
                    },
                );
                let name = row.map_or_else(
                    || {
                        if cpu && selected.measured > 0 {
                            "No CPU activity".into()
                        } else {
                            "No reading".into()
                        }
                    },
                    |r| format!("{}   ·   PID {}", r.name, r.key.pid),
                );
                rounded(
                    dc,
                    rect(left, top, right, top + p(76)),
                    p(12),
                    t.panel,
                    t.line,
                );
                text(
                    label,
                    left + p(15),
                    right - p(100),
                    top + p(6),
                    top + p(34),
                    2,
                    t.muted,
                    DT_LEFT,
                );
                text(
                    &value,
                    right - p(100),
                    right - p(15),
                    top + p(6),
                    top + p(34),
                    2,
                    accent,
                    DT_RIGHT,
                );
                text(
                    &name,
                    left + p(15),
                    right - p(15),
                    top + p(33),
                    top + p(68),
                    0,
                    t.text,
                    DT_LEFT,
                );
            }
        }
        let hint = if users.unavailable {
            "Session names unavailable. Press Enter to filter by session ID.".into()
        } else if users.unknown > 0 {
            format!("{} processes have no session ID.", users.unknown)
        } else {
            "↑ ↓   Select session   ·   Enter or ›   Show processes   ·   Click a top process to locate it".into()
        };
        text(&hint, p(19), w - p(136), h - p(55), h, 0, t.muted, DT_LEFT);
        if count > size {
            text(
                &format!("{}–{} of {}", start + 1, (start + size).min(count), count),
                w - p(135),
                w - p(19),
                h - p(55),
                h,
                2,
                t.teal,
                DT_RIGHT,
            );
        }
    }

    pub(super) unsafe fn image_view(&self, info: &crate::ui::image_info::ImageInfo) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        self.perf_header(&format!("PID {}   ·   {}", info.key.pid, info.name));
        for (i, (id, label)) in [
            (FILE_DETAILS, "File details"),
            (FILE_SECURITY, "Security"),
            (COMMAND_LINE, "Command line"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = a.image_tab_rect(i as i32);
            let active = info.tab() == id;
            if active {
                rounded(
                    dc,
                    r,
                    p(14),
                    t.selected,
                    if t.contrast { t.teal } else { t.selected },
                );
            }
            draw(
                dc,
                label,
                r,
                a.fonts[3],
                if active {
                    t.selection_ink(true, t.teal)
                } else {
                    t.muted
                },
                DT_CENTER,
            );
        }
        text(
            "Refresh   F5",
            w - p(136),
            w - p(18),
            p(55),
            p(97),
            2,
            t.teal,
            DT_CENTER,
        );
        if info.command.is_some() {
            rounded(
                dc,
                rect(p(18), p(106), w - p(18), h - p(51)),
                p(14),
                t.panel,
                t.line,
            );
            text(
                "Arguments may contain private information. Check before sharing.",
                p(32),
                w - p(32),
                p(110),
                p(152),
                2,
                t.amber,
                DT_LEFT,
            );
            text(
                "Select text to copy   ·   Ctrl+A selects all   ·   Ctrl+C copies the selection",
                p(19),
                w - p(19),
                h - p(48),
                h,
                0,
                t.muted,
                DT_LEFT,
            );
            return;
        }
        let Some(Ok(details)) = &info.result else {
            let msg = match &info.result {
                Some(Err(msg)) => *msg,
                _ if info.security => "Reading security details and calculating SHA-256…",
                _ => "Reading file information…",
            };
            text(msg, p(19), w - p(19), p(100), h, 0, t.muted, DT_CENTER);
            return;
        };
        rounded(
            dc,
            rect(p(18), p(106), w - p(18), p(170)),
            p(14),
            t.panel,
            t.line,
        );
        text(
            "Executable path",
            p(33),
            w - p(250),
            p(109),
            p(136),
            2,
            t.muted,
            DT_LEFT,
        );
        text(
            &details.path,
            p(33),
            w - p(250),
            p(134),
            p(164),
            0,
            t.text,
            DT_LEFT | DT_PATH_ELLIPSIS,
        );
        text(
            "Copy path",
            w - p(248),
            w - p(138),
            p(107),
            p(169),
            2,
            t.teal,
            DT_CENTER,
        );
        text(
            "Open folder",
            w - p(138),
            w - p(18),
            p(107),
            p(169),
            2,
            t.teal,
            DT_CENTER,
        );
        use crate::actions::image::Signature;
        let ink = match &details.signature {
            Signature::Verified(_) | Signature::Catalog(_) => t.teal,
            Signature::Failed(_) => t.danger,
            Signature::Missing | Signature::Unavailable | Signature::CatalogError(_) => t.muted,
        };
        text(
            "Digital signature",
            p(20),
            p(186),
            p(172),
            p(212),
            0,
            t.muted,
            DT_LEFT,
        );
        text(
            &details.signature.label(),
            p(189),
            w - p(20),
            p(172),
            p(212),
            2,
            ink,
            DT_LEFT,
        );
        self.fill(p(18), p(212), w - p(36), 1, t.line);
        if info.security {
            if let Some(security) = &details.security {
                self.security_view(security);
            }
            return;
        }
        let step = ((h - p(258)) / 5).min(p(83));
        for (i, (label, value)) in details.fields.iter().enumerate() {
            let (left, right) = if i % 2 == 0 {
                (p(20), w / 2 - p(15))
            } else {
                (w / 2 + p(15), w - p(20))
            };
            let y = p(214) + (i / 2) as i32 * step;
            let mid = y + step / 2;
            text(label, left, right, mid - p(24), mid, 0, t.muted, DT_LEFT);
            text(
                value,
                left,
                right,
                mid - p(1),
                mid + p(24),
                2,
                t.text,
                DT_LEFT,
            );
            if i < 8 {
                self.fill(left, y + step, right - left, 1, t.line);
            }
        }
        self.fill(p(18), h - p(42), w - p(36), 1, t.line);
        let msg = a.notice.as_ref().map_or(
            "Local trust   ·   Embedded and SHA-256 catalog signatures   ·   Revocation not checked",
            |n| n.0.as_str(),
        );
        text(msg, p(19), w - p(19), h - p(42), h, 0, t.muted, DT_LEFT);
    }
    unsafe fn security_view(&self, security: &crate::actions::image::Security) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let badge = |x, y, end, bottom, label: &str, font: usize, color| {
            draw(
                dc,
                label,
                rect(x, y, end, bottom),
                a.fonts[font],
                color,
                DT_LEFT,
            );
        };
        let flag = |value: Option<bool>| match value {
            Some(true) => "Yes",
            Some(false) => "No",
            None => "Unavailable",
        };
        let marker = |value: Option<bool>| if value == Some(true) { t.amber } else { t.text };
        let top = p(224);
        let hash_top = h - p(138);
        let gap = p(10);
        let row = (hash_top - top) / 2;
        let explain = row - gap >= p(92);
        for (i, (label, value, ink, hint)) in [
            (
                "Elevated",
                flag(security.elevated),
                marker(security.elevated),
                match security.elevated {
                    Some(true) => "The process has elevated privileges.",
                    Some(false) => "The process runs without elevation.",
                    None => "Windows did not report elevation.",
                },
            ),
            (
                "Integrity level",
                security.integrity.unwrap_or("Unavailable"),
                t.text,
                match security.integrity {
                    Some("Medium") => "Typical for desktop apps in a user session.",
                    Some("Low") => "Restricted access to higher-integrity objects.",
                    Some("High") => "Common for apps run as administrator.",
                    Some("System") => "Common for Windows services.",
                    None => "Windows did not report an integrity level.",
                    _ => "Windows uses this level to restrict writes.",
                },
            ),
            (
                "AppContainer",
                flag(security.app_container),
                t.text,
                match security.app_container {
                    Some(true) => "AppContainer limits access to resources.",
                    Some(false) => "Runs outside AppContainer isolation.",
                    None => "Windows did not report AppContainer status.",
                },
            ),
            (
                "UI access",
                flag(security.ui_access),
                marker(security.ui_access),
                match security.ui_access {
                    Some(true) => "Can interact with higher-integrity windows.",
                    Some(false) => "No UI access exception for elevated windows.",
                    None => "Windows did not report UI access.",
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let (left, right) = if i % 2 == 0 {
                (p(18), w / 2 - gap / 2)
            } else {
                (w / 2 + gap / 2, w - p(18))
            };
            let y = top + (i / 2) as i32 * row;
            let mid = y + (row - gap) / 2 - if explain { p(14) } else { 0 };
            rounded(
                dc,
                rect(left, y, right, y + row - gap),
                p(12),
                t.panel,
                t.line,
            );
            badge(
                left + p(15),
                mid - p(24),
                right - p(12),
                mid,
                label,
                0,
                t.muted,
            );
            badge(
                left + p(15),
                mid - p(1),
                right - p(12),
                mid + p(24),
                value,
                3,
                ink,
            );
            if explain {
                badge(
                    left + p(15),
                    mid + p(28),
                    right - p(12),
                    mid + p(52),
                    hint,
                    0,
                    t.muted,
                );
            }
        }
        rounded(
            dc,
            rect(p(18), hash_top, w - p(18), h - p(50)),
            p(14),
            t.panel,
            t.line,
        );
        let copy = a.hash_rect();
        badge(
            p(33),
            copy.top,
            copy.left,
            copy.bottom,
            "File hash   ·   SHA-256",
            2,
            t.muted,
        );
        if security.digest.is_some() {
            draw(dc, "Copy hash", copy, a.fonts[2], t.teal, DT_CENTER);
        }
        badge(
            p(33),
            copy.bottom,
            w - p(33),
            h - p(57),
            security
                .digest
                .as_deref()
                .unwrap_or("Unavailable for this file"),
            0,
            t.text,
        );
        let msg = a.notice.as_ref().map_or(
            "Current file on disk   ·   Local signature check excludes revocation",
            |n| n.0.as_str(),
        );
        badge(p(19), h - p(46), w - p(19), h, msg, 0, t.muted);
    }
    pub(super) unsafe fn scheduling_view(&self, s: &Scheduling) {
        let a = self.a;
        let (w, h, t, dc) = (a.page_width(), a.height, a.theme, self.dc);
        let p = |v| a.px(v);
        let text = |s: &str, x, end, y, b, font: usize, color, align| {
            draw(dc, s, rect(x, y, end, b), a.fonts[font], color, align)
        };
        self.perf_header(&format!("{}    ·    PID {}", s.name, s.key.pid));
        text(
            "Priority and affinity",
            p(18),
            w - p(352),
            p(49),
            p(102),
            1,
            t.text,
            DT_LEFT,
        );
        text(
            "Reload   F5",
            w - p(141),
            w - p(18),
            p(55),
            p(96),
            2,
            t.teal,
            DT_CENTER,
        );
        let Some((old, new)) = s.settings else {
            text(s.status, p(18), w - p(18), p(102), h, 0, t.amber, DT_CENTER);
            return;
        };
        let efficiency = new.efficiency();
        let label = if new.power.is_none() {
            "Efficiency unavailable"
        } else if efficiency {
            "Efficiency mode   ·   On"
        } else if new.eco() {
            "EcoQoS   ·   Custom"
        } else {
            "Efficiency mode   ·   Off"
        };
        let border = if efficiency { t.teal } else { t.edge };
        let bg = if efficiency { t.selected } else { t.panel };
        rounded(
            dc,
            rect(w - p(346), p(58), w - p(144), p(94)),
            p(14),
            bg,
            border,
        );
        text(
            label,
            w - p(344),
            w - p(146),
            p(58),
            p(94),
            2,
            if efficiency {
                t.selection_ink(true, t.teal)
            } else if new.power.is_none() {
                t.muted
            } else {
                t.text
            },
            DT_CENTER,
        );
        text(
            "Priority class",
            p(19),
            p(180),
            p(96),
            p(128),
            2,
            t.text,
            DT_LEFT,
        );
        text(
            if new.priority == LEVELS[4].0 {
                "High priority can make Windows less responsive."
            } else if new.power.is_some() {
                "E   Efficiency mode     ·     1 – 5   Select priority"
            } else {
                "1 – 5   Select priority"
            },
            p(182),
            w - p(18),
            p(96),
            p(128),
            0,
            if new.priority == LEVELS[4].0 {
                t.amber
            } else {
                t.muted
            },
            DT_RIGHT,
        );
        let edge = |i, n| p(18) + (w - p(36)) * i / n;
        rounded(
            dc,
            rect(p(18), p(131), w - p(18), p(173)),
            p(13),
            t.panel,
            t.edge,
        );
        for (i, (value, label)) in LEVELS.iter().enumerate() {
            let (x, r) = (edge(i as i32, 5), edge(i as i32 + 1, 5));
            let on = *value == new.priority;
            if on {
                rounded(
                    dc,
                    rect(x + p(3), p(134), r - p(3), p(170)),
                    p(11),
                    t.accent,
                    t.accent,
                );
            }
            text(
                label,
                x,
                r,
                p(131),
                p(173),
                2,
                if on { t.on_accent } else { t.muted },
                DT_CENTER,
            );
        }
        if new.allowed != 0 {
            text(
                &format!(
                    "Logical processors    ·    {} of {} selected",
                    new.mask.count_ones(),
                    new.allowed.count_ones()
                ),
                p(19),
                w - p(165),
                p(181),
                p(220),
                2,
                t.text,
                DT_LEFT,
            );
            text(
                "All",
                w - p(155),
                w - p(87),
                p(181),
                p(220),
                2,
                t.teal,
                DT_CENTER,
            );
            text(
                "Clear",
                w - p(87),
                w - p(18),
                p(181),
                p(220),
                2,
                t.teal,
                DT_CENTER,
            );
            for i in 0..(usize::BITS - new.allowed.leading_zeros()) as i32 {
                let (x, r) = (edge(i % 16, 16) + p(2), edge(i % 16 + 1, 16) - p(2));
                let y = p(223) + i / 16 * p(36);
                let on = new.mask & (1usize << i) != 0;
                let available = new.allowed & (1usize << i) != 0;
                let color = if on { t.selected } else { t.panel };
                rounded(
                    dc,
                    rect(x, y, r, y + p(31)),
                    p(9),
                    color,
                    if i as usize == s.cursor {
                        t.teal
                    } else {
                        t.edge
                    },
                );
                text(
                    &i.to_string(),
                    x,
                    r,
                    y,
                    y + p(31),
                    2,
                    if on {
                        t.selection_ink(true, t.teal)
                    } else if available {
                        t.muted
                    } else {
                        t.edge
                    },
                    DT_CENTER,
                );
                if on {
                    self.fill(
                        x + (r - x) / 3,
                        y + p(27),
                        (r - x) / 3,
                        p(2),
                        t.selection_ink(true, t.teal),
                    );
                }
                // In contrast themes edge and accent are both window text.
                // Keep the keyboard cursor distinct from enabled CPUs.
                if t.contrast && i as usize == s.cursor {
                    let inset = p(3);
                    DrawFocusRect(
                        dc,
                        &rect(x + inset, y + inset, r - inset, y + p(31) - inset),
                    );
                }
            }
        } else {
            text(
                "Affinity is unavailable on this process or processor-group configuration.",
                p(19),
                w - p(19),
                p(184),
                p(238),
                0,
                t.amber,
                DT_LEFT,
            );
        }
        let summary = if !new.valid() {
            "Choose at least one logical processor.".to_owned()
        } else if old == new {
            format!(
                "{}    ·    {} priority    ·    Changes apply to this process instance.",
                if s.status.is_empty() {
                    "Unchanged"
                } else {
                    s.status
                },
                old.label()
            )
        } else {
            let mut line = if new.priority == old.priority {
                format!("{} priority", old.label())
            } else {
                format!("{} → {} priority", old.label(), new.label())
            };
            if new.power != old.power {
                line.push_str(if new.eco() {
                    "    ·    EcoQoS on"
                } else {
                    "    ·    Windows controls power"
                });
            }
            if new.mask != old.mask {
                line.push_str(&format!(
                    "     ·     {} → {}",
                    cpu_list(old.mask, new.allowed),
                    cpu_list(new.mask, new.allowed)
                ));
            }
            line
        };
        self.fill(p(18), h - p(113), w - p(36), 1, t.line);
        text(
            &summary,
            p(19),
            w - p(18),
            h - p(111),
            h - p(65),
            2,
            if old != new { t.amber } else { t.muted },
            DT_LEFT,
        );
        let hint = if s.review {
            "Ctrl+Enter   Apply changes to this PID"
        } else {
            "Arrows   Move    ·    Space   Toggle    ·    Ctrl+Enter   Review"
        };
        text(
            hint,
            p(18),
            w - p(if s.review { 300 } else { 164 }),
            h - p(63),
            h - p(19),
            0,
            t.muted,
            DT_LEFT,
        );
        let right = if s.review { w - p(156) } else { w - p(18) };
        if s.review {
            text(
                "Edit",
                w - p(151),
                w - p(18),
                h - p(63),
                h - p(19),
                2,
                t.teal,
                DT_CENTER,
            );
        }
        let color = if s.dirty() { t.accent } else { t.panel };
        rounded(
            dc,
            rect(right - p(133), h - p(61), right, h - p(21)),
            p(13),
            color,
            if s.dirty() { color } else { t.edge },
        );
        text(
            if s.review { "Apply" } else { "Review" },
            right - p(133),
            right,
            h - p(63),
            h - p(19),
            2,
            if s.dirty() { t.on_accent } else { t.muted },
            DT_CENTER,
        );
    }
}
