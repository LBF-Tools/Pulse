//! A fixed, read-only set of process instances. No PID-only retries.
use super::{History, Key, Reading};

pub const LIMIT: usize = 8;
pub type Batch = Vec<(Key, Result<Reading, &'static str>)>;

pub struct Track {
    pub key: Key,
    pub name: String,
    pub history: History,
    pub stopped: Option<&'static str>,
}

impl Track {
    pub fn new(key: Key, name: String) -> Self {
        Self {
            key,
            name,
            history: History::default(),
            stopped: (key.born == 0).then_some("Identity unavailable"),
        }
    }

    // Bind command-line PIDs exactly once. Failure is permanent for this
    // session, even if a different process subsequently gets the same PID.
    pub fn bind(pid: u32) -> Self {
        let born = crate::collect::open(pid, 0)
            .and_then(|h| crate::collect::times(&h))
            .map_or(0, |v| v.0);
        let key = Key { pid, born };
        let name = crate::actions::path(key)
            .ok()
            .and_then(|path| {
                std::path::Path::new(&path)
                    .file_name()?
                    .to_str()
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "Process".into());
        Self::new(key, name)
    }

    pub fn receive(&mut self, key: Key, sample: Result<Reading, &'static str>) {
        if self.key != key || self.stopped.is_some() {
            return;
        }
        match sample {
            Ok(r) => self.history.push(r),
            Err(msg) => self.stopped = Some(msg),
        }
    }
}

pub fn parse(args: impl Iterator<Item = std::ffi::OsString>) -> Option<Vec<u32>> {
    let mut ids = Vec::new();
    for arg in args {
        let digits = arg.to_str()?;
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let pid = digits.parse::<u32>().ok()?;
        if pid == 0 || ids.contains(&pid) || ids.len() >= LIMIT {
            return None;
        }
        ids.push(pid);
    }
    (!ids.is_empty()).then_some(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_unique_positive_pids_only() {
        let ids = |s: &str| parse(s.split_whitespace().map(Into::into));
        assert_eq!(ids("12 404 80"), Some(vec![12, 404, 80]));
        assert_eq!(ids("1 2 3 4 5 6 7 8").unwrap().len(), LIMIT);
        for bad in [
            "",
            "0",
            "3 03",
            "+3",
            "-1",
            "12.exe",
            "*",
            "4294967296",
            "1 2 3 4 5 6 7 8 9",
        ] {
            assert!(ids(bad).is_none());
        }
    }

    #[test]
    fn changed_and_stopped_instances_never_acquire_samples() {
        let mut track = Track::bind(std::process::id());
        let key = track.key;
        let reading = super::super::read(key).unwrap();
        track.receive(
            Key {
                born: key.born + 1,
                ..key
            },
            Ok(reading),
        );
        assert!(track.history.points.is_empty());
        track.receive(key, Ok(reading));
        track.receive(key, Err("gone"));
        track.receive(key, Ok(reading));
        assert_eq!(track.history.points.len(), 1);
        assert_eq!(track.stopped, Some("gone"));
        let mut unknown = Track::new(Key { born: 0, ..key }, "missing".into());
        unknown.receive(unknown.key, Ok(reading));
        assert!(unknown.history.points.is_empty());
    }
}
