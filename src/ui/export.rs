//! Capture the current projection once. The Save dialog can pump more live samples.
use super::*;
use crate::model::{memory::Change, Row};
use std::{
    ffi::OsString,
    fmt::Write,
    fs::{self, OpenOptions},
    io::{self, Write as _},
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    thread,
};
use windows_sys::Win32::UI::Controls::Dialogs::*;

pub(super) const SAVED: u32 = WM_APP + 6;
pub(super) type Job = thread::JoinHandle<io::Result<usize>>;

const LIVE: [&str; columns::COUNT] = [
    "Process name",
    "PID",
    "CPU (%)",
    "Working set (bytes)",
    "Threads",
    "Peak CPU 60 s (%)",
    "Read I/O (bytes/s)",
    "Write I/O (bytes/s)",
    "Handles",
    "Private commit (bytes)",
    "CPU time (s)",
    "Started (local)",
    "Age (s)",
    "Working set change (bytes)",
    "Private commit change (bytes)",
];
const EXITS: [&str; 6] = [
    "Process name",
    "PID",
    "Last seen (s ago)",
    "Working set (bytes)",
    "Last CPU (%)",
    "Peak CPU (%)",
];

// Only names come from arbitrary text. Quote them and neutralize spreadsheet
// formula prefixes, including ones hidden behind leading whitespace.
fn name(out: &mut String, s: &str) {
    out.push('"');
    let first =
        s.trim_start_matches(|c: char| c.is_whitespace() || c.is_control() || c == '\u{feff}');
    if first.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠']) {
        out.push('\'');
    }
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\"\""),
            c if c.is_control() => out.push(' '),
            _ => out.push(ch),
        }
    }
    out.push('"');
}

fn metric(out: &mut String, r: &Row, id: usize, group: bool) {
    let n = match id {
        0 => return name(out, &r.name),
        1 if !group => Some(u64::from(r.key.pid)),
        2 | 5 => {
            if let Some(value) = r.display_value(id) {
                let _ = write!(out, "{}.{}", value / 10, value % 10);
            }
            return;
        }
        3 => r.memory,
        4 | 6..=8 => r.display_value(id),
        9 => r.details.map(|d| d.private_bytes),
        10 => {
            if let Some(ticks) = r.ticks {
                let _ = write!(out, "{}.{:07}", ticks / 10_000_000, ticks % 10_000_000);
            }
            return;
        }
        11 if r.key.born != 0 => {
            let time = crate::timing::started(r.key.born);
            if time != "Unknown" {
                out.push_str(&time);
            }
            return;
        }
        12 => r.age.map(u64::from),
        _ => None,
    };
    if let Some(n) = n {
        let _ = write!(out, "{n}");
    }
}

fn table(headers: &[&str], order: &[usize], extra: &str, count: usize) -> String {
    let mut out = String::with_capacity(128 + count * 80);
    out.push('\u{feff}');
    for (i, &id) in order.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(headers[id]);
    }
    out.push_str(extra);
    out.push_str("\r\n");
    out
}

fn live(view: &View, order: &[usize]) -> Option<String> {
    let extra = match view.mode {
        Mode::List => "",
        Mode::Tree => ",Depth",
        Mode::Apps => ",Row type",
    };
    let mut out = table(&LIVE, order, extra, view.order.len());
    for pos in 0..view.order.len() {
        let row = view.display(pos)?;
        let group = view.row(pos).is_none();
        for (i, &id) in order.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            match id {
                RAM_CHANGE | PRIVATE_CHANGE => match view.memory_change(pos, id) {
                    Change::Bytes(n) => {
                        let _ = write!(out, "{n}");
                    }
                    Change::New => out.push_str("New"),
                    Change::Missing => {}
                },
                _ => metric(&mut out, row, id, group),
            }
        }
        match view.mode {
            Mode::List => {}
            Mode::Tree => {
                let _ = write!(out, ",{}", view.tree_depth(pos));
            }
            Mode::Apps => out.push_str(if group { ",Group" } else { ",Process" }),
        }
        out.push_str("\r\n");
    }
    Some(out)
}

fn exited(out: &mut String, exit: &crate::model::exits::Exit, order: &[usize], now: Instant) {
    for (i, &id) in order.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if id == 2 {
            let _ = write!(
                out,
                "{}",
                now.saturating_duration_since(exit.seen).as_secs()
            );
        } else {
            metric(out, &exit.row, if id == 4 { 2 } else { id }, false);
        }
    }
    out.push_str("\r\n");
}

impl App {
    pub(super) fn can_export(&self) -> bool {
        (self.live_table() || self.review.is_some())
            && !self.paused
            && !self.locked
            && self.export.is_none()
            && self.table_len() > 0
    }
    unsafe fn capture_csv(&self) -> Option<String> {
        let order = self.column_order();
        if order.len() != self.table_columns().iter().count() {
            return None;
        }
        if self.review.is_none() {
            return live(&self.view, &order);
        }
        let now = Instant::now();
        let mut out = table(&EXITS, &order, "", self.table_len());
        for pos in 0..self.table_len() {
            exited(&mut out, self.exit_at(pos)?, &order, now);
        }
        Some(out)
    }
}

// Write beside the destination so a short write cannot truncate a previous report.
// Windows confirms replacement in the picker before this path is submitted.
fn save(path: &Path, data: &str) -> io::Result<()> {
    let tmp = path.with_file_name(format!(
        ".pulse-{}-{}.tmp",
        std::process::id(),
        crate::timing::now()
    ));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let written = file
        .write_all(data.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

unsafe fn warning(h: HWND, message: &str) {
    MessageBoxW(
        h,
        wide(message).as_ptr(),
        w!("Export table as CSV — Pulse"),
        MB_ICONWARNING,
    );
}

pub(super) unsafe fn choose(h: HWND) {
    if IsWindowEnabled(h) == 0 {
        return;
    }
    let Some((csv, count, label)) = APP.with(|slot| {
        let mut state = slot.try_borrow_mut().ok()?;
        let a = state.as_mut()?;
        if !a.can_export() {
            a.note(if a.export.is_some() {
                "Already saving a CSV."
            } else {
                "No rows to export."
            });
            InvalidateRect(h, null(), 0);
            return None;
        }
        let label = if a.review.is_some() {
            "Recent exits"
        } else {
            match a.view.mode {
                Mode::List => "Processes",
                Mode::Tree => "Process tree",
                Mode::Apps => "Apps",
            }
        };
        Some((a.capture_csv(), a.table_len(), label))
    }) else {
        return;
    };
    let Some(csv) = csv else {
        return warning(h, "Could not read the table. Try again.");
    };
    let stamp = crate::timing::started(crate::timing::now())
        .replace(':', "-")
        .replace("  ", " ");
    let mut buffer = wide(&format!("Pulse {label} {stamp}.csv"));
    buffer.resize(32768, 0);
    let title = wide(&format!(
        "Export {label} — {count} {}",
        if count == 1 { "row" } else { "rows" }
    ));
    let mut picker = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrTitle: title.as_ptr(),
        lpstrFilter: w!("CSV (UTF-8, comma separated)\0*.csv\0"),
        lpstrDefExt: w!("csv"),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        nFilterIndex: 1,
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_OVERWRITEPROMPT
            | OFN_PATHMUSTEXIST
            | OFN_DONTADDTORECENT
            | OFN_HIDEREADONLY
            | OFN_NOTESTFILECREATE
            | OFN_NODEREFERENCELINKS,
        ..Default::default()
    };
    if GetSaveFileNameW(&mut picker) == 0 {
        if CommDlgExtendedError() != 0 {
            warning(h, "Windows could not open the Save dialog.");
        }
        return;
    }
    let Some(len) = buffer.iter().position(|&n| n == 0) else {
        return;
    };
    let path = PathBuf::from(OsString::from_wide(&buffer[..len]));
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("csv"))
    {
        return warning(h, "Choose a filename ending in .csv. No file was written.");
    }
    // A slow destination must not hold up process actions or sampling.
    let address = h as usize;
    let Ok(job) = thread::Builder::new().spawn(move || {
        let result = save(&path, &csv).map(|()| count);
        PostMessageW(address as HWND, SAVED, 0, 0);
        result
    }) else {
        return warning(h, "Could not start the export.");
    };
    APP.with(|slot| {
        if let Some(a) = slot.borrow_mut().as_mut() {
            a.export = Some(job);
            a.note("Saving CSV…");
            InvalidateRect(h, null(), 0);
        }
    });
}

pub(super) unsafe fn complete(h: HWND) {
    let Some(job) = APP.with(|slot| slot.borrow_mut().as_mut()?.export.take()) else {
        return;
    };
    match job.join() {
        Ok(Ok(count)) => APP.with(|slot| {
            if let Some(a) = slot.borrow_mut().as_mut() {
                let unit = if count == 1 { "row" } else { "rows" };
                a.note(&format!("Saved {count} {unit} to CSV."));
                InvalidateRect(h, null(), 0);
            }
        }),
        Ok(Err(err)) => warning(h, &format!("Could not save the CSV.\n\n{err}")),
        Err(_) => warning(h, "The CSV export did not finish."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{exits::Exit, Details};

    fn sample() -> View {
        let mut v = View::default();
        let rows = (10..13)
            .map(|pid| Row {
                key: Key {
                    pid,
                    born: pid.into(),
                },
                parent: pid - 1,
                name: "test.exe".into(),
                search: "test.exe".into(),
                memory: Some(u64::from(pid) * 1000),
                cpu: Some(12.5),
                peak: Some(36.0),
                ..Default::default()
            })
            .collect();
        v.snap = Some(Snapshot {
            rows,
            cpu: None,
            ram: None,
            at: Instant::now(),
            fallback: false,
        });
        v.rebuild();
        v
    }

    #[test]
    fn csv_preserves_projection_and_snapshot_before_dialog() {
        let mut v = sample();
        let csv = live(&v, &[0, 3, 1]).unwrap();
        v.filter = "pid:11".into();
        v.rebuild();
        assert_eq!(csv, "\u{feff}Process name,Working set (bytes),PID\r\n\"test.exe\",12000,12\r\n\"test.exe\",11000,11\r\n\"test.exe\",10000,10\r\n");
        assert_eq!(
            live(&v, &[0, 1]).unwrap(),
            "\u{feff}Process name,PID\r\n\"test.exe\",11\r\n"
        );
    }

    #[test]
    fn csv_preserves_tree_context_and_only_shown_members() {
        let mut v = sample();
        v.mode = Mode::Tree;
        v.filter = "pid:12".into();
        v.rebuild();
        assert_eq!(
            live(&v, &[1]).unwrap(),
            "\u{feff}PID,Depth\r\n10,0\r\n11,1\r\n12,2\r\n"
        );
        v.toggle(1);
        assert_eq!(
            live(&v, &[1]).unwrap(),
            "\u{feff}PID,Depth\r\n10,0\r\n11,1\r\n"
        );
        v.mode = Mode::Apps;
        v.filter.clear();
        v.rebuild();
        assert_eq!(
            live(&v, &[1, 3]).unwrap(),
            "\u{feff}PID,Working set (bytes),Row type\r\n,33000,Group\r\n"
        );
        v.toggle(0);
        let csv = live(&v, &[1, 3]).unwrap();
        assert_eq!(csv.matches(",Process\r\n").count(), 3);
        assert_eq!(csv.matches(",Group\r\n").count(), 1);
    }

    #[test]
    fn csv_quotes_and_guards_untrusted_names() {
        for prefix in ["=", "+", "-", "@", " \t=", "\u{feff}＝", "\r\n@"] {
            let mut out = String::new();
            name(&mut out, &format!("{prefix}cmd.exe"));
            assert!(out.starts_with("\"'"));
            assert!(!out.contains(['\t', '\n', '\r']));
        }
        let mut out = String::new();
        name(&mut out, "作業, \"a\".exe");
        assert_eq!(out, "\"作業, \"\"a\"\".exe\"");
    }

    #[test]
    fn csv_unrounded_counts_missing_values_and_signed_deltas() {
        let mut v = sample();
        v.reset_baseline();
        let rows = &mut v.snap.as_mut().unwrap().rows;
        let r = &mut rows[0];
        r.threads = 12;
        r.age = Some(3602);
        r.memory = Some(9901);
        r.io = Some([1025, 0]);
        r.details = Some(Details {
            handles: 5,
            session: 88,
            private_bytes: 875,
        });
        r.ticks = Some(10_234_567);
        rows[1].key.born = 100;
        v.rebuild();
        let csv = live(&v, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14]).unwrap();
        assert!(
            csv.contains("10,12.5,9901,12,36.0,1025,0,5,875,1.0234567,3602,-99,\r\n"),
            "{csv}"
        );
        assert!(csv.contains(",New,New\r\n"));
        assert!(!csv.contains("88,"));
    }

    #[test]
    fn csv_exits_use_one_clock_and_exit_metric_ids() {
        let now = Instant::now();
        let exit = Exit {
            row: sample().row(0).unwrap().clone(),
            seen: now - Duration::from_secs(8),
        };
        let mut out = String::new();
        exited(&mut out, &exit, &[0, 4, 1, 2, 5, 3], now);
        assert_eq!(out, "\"test.exe\",12.5,12,8,36.0,12000\r\n");
    }

    #[test]
    fn csv_replacement_is_complete_or_original_survives() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!(
            "pulse-csv-{}-{}",
            std::process::id(),
            crate::timing::now()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("テスト report.csv");
        save(&path, "first").unwrap();
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(save(&path, "second").is_err());
        drop(lock);
        assert_eq!(fs::read_to_string(&path).unwrap(), "first");
        save(&path, "final").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "final");
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
