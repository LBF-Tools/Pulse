//! Freeze the reviewed identities, then preflight the complete family before ending any member.
use super::*;
use crate::model::{is_parent, Row};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
pub struct Member {
    pub key: Key,
    pub parent: u32,
    pub depth: usize,
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub struct Plan(Vec<Member>);

impl Plan {
    pub fn members(&self) -> &[Member] {
        &self.0
    }

    pub fn root(&self) -> Key {
        self.0[0].key
    }

    pub fn build(rows: &[Row], root: Key) -> Result<Self> {
        let mut children = HashMap::<u32, Vec<&Row>>::new();
        let mut seen = HashSet::with_capacity(rows.len());
        let mut first = None;
        for row in rows {
            if !seen.insert(row.key.pid) {
                return Err("Duplicate PID. Refresh and retry.");
            }
            if row.key == root {
                first = Some(row);
            }
            children.entry(row.parent).or_default().push(row);
        }
        let first = first.ok_or("Process changed or exited.")?;
        let mut pending = vec![(first, 0usize)];
        let mut members = Vec::new();
        while let Some((row, depth)) = pending.pop() {
            if !row.actionable() {
                return Err("Tree includes Pulse or a protected process.");
            }
            members.push(Member {
                key: row.key,
                parent: row.parent,
                depth,
                name: row.name.clone(),
            });
            let Some(mut nested) = children.remove(&row.key.pid) else {
                continue;
            };
            // Canonical preorder is independent of the current UI sort, filters,
            // collapsed groups and the order Windows enumerated these records.
            nested.sort_unstable_by_key(|r| std::cmp::Reverse(r.key.pid));
            for child in nested {
                if child.key.born == 0 || child.key.born == row.key.born {
                    return Err("Cannot verify a child’s start time.");
                }
                // A child older than its purported parent belongs to a prior PID owner.
                if is_parent(row.key, child) {
                    pending.push((child, depth + 1));
                }
            }
        }
        if members.len() < 2 {
            return Err("No verified child processes.");
        }
        Ok(Self(members))
    }

    pub fn matches(&self, rows: &[Row]) -> bool {
        Self::build(rows, self.root()).as_ref() == Ok(self)
    }
}

pub fn end(plan: Plan) -> Result<String> {
    let own = suspension::logon(unsafe { GetCurrentProcess() })?;
    let mut handles = Vec::with_capacity(plan.0.len());
    // Hold every verified handle through the operation. Never reopen by PID
    // after preflight or add a new target to a previously approved plan.
    for member in &plan.0 {
        let h = target(member.key, PROCESS_TERMINATE)?;
        let other = suspension::logon(h.0)?;
        if (own.HighPart, own.LowPart) != (other.HighPart, other.LowPart) {
            return Err("Tree crosses sign-in sessions.");
        }
        handles.push(h);
    }
    let fresh =
        crate::collect::Collector::verified_rows().ok_or("Could not verify the process tree.")?;
    if !plan.matches(&fresh)
        || handles
            .iter()
            .any(|h| unsafe { WaitForSingleObject(h.0, 0) } != WAIT_TIMEOUT)
    {
        return Err("Tree changed. Review it again.");
    }
    // Children first. Termination is asynchronous and cannot be rolled back.
    // Bound the entire wait, regardless of how many processes were selected.
    let mut failed = 0;
    for h in handles.iter().rev() {
        if unsafe { TerminateProcess(h.0, 1) } == 0
            && unsafe { WaitForSingleObject(h.0, 0) } != WAIT_OBJECT_0
        {
            failed += 1;
        }
    }
    let until = Instant::now() + Duration::from_secs(2);
    let mut exited = 0;
    for h in &handles {
        let ms = until.saturating_duration_since(Instant::now()).as_millis() as u32;
        if unsafe { WaitForSingleObject(h.0, ms) } == WAIT_OBJECT_0 {
            exited += 1;
        }
    }
    let total = handles.len();
    Ok(if exited == total {
        format!("Process tree ended  ·  {total} processes exited")
    } else {
        format!("{exited} of {total} exited  ·  {failed} requests failed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(pid: u32, parent: u32, born: u64) -> Row {
        Row {
            key: Key { pid, born },
            parent,
            name: format!("{pid}.exe"),
            ..Default::default()
        }
    }
    fn family() -> Vec<Row> {
        vec![
            row(101, 10, 5),
            row(105, 101, 6),
            row(103, 101, 7),
            row(107, 103, 10),
            row(111, 101, 2),
            row(113, 3, 7),
        ]
    }
    #[test]
    fn tree_excludes_unrelated_and_reused_parents_and_orders_children_first() {
        let mut rows = family();
        let plan = Plan::build(&rows, rows[0].key).unwrap();
        assert_eq!(
            plan.members()
                .iter()
                .rev()
                .map(|m| (m.key.pid, m.depth))
                .collect::<Vec<_>>(),
            [(105, 1), (107, 2), (103, 1), (101, 0)]
        );
        rows.reverse();
        assert!(plan.matches(&rows));
        rows[0].name = "elsewhere".into();
        assert!(plan.matches(&rows));
    }
    #[test]
    fn tree_detects_changes_even_when_pids_or_counts_match() {
        let rows = family();
        let plan = Plan::build(&rows, rows[0].key).unwrap();
        for change in 0..6 {
            let mut r = rows.clone();
            match change {
                0 => r[1].key.born += 1,
                1 => r[3].parent = 101,
                2 => r[0].key.born += 1,
                3 => {
                    r.remove(1);
                }
                4 => r.push(row(115, 103, 12)),
                _ => r[1].name = "changed.exe".into(),
            }
            assert!(!plan.matches(&r));
        }
    }
    #[test]
    fn incomplete_ambiguous_or_protected_families_fail_closed() {
        let rows = family();
        let root = rows[0].key;
        for bad in [
            row(115, 101, 0),
            row(115, 101, 5),
            row(103, 101, 9),
            row(4, 101, 6),
            row(std::process::id(), 101, 8),
        ] {
            let mut r = rows.clone();
            r.push(bad);
            assert!(Plan::build(&r, root).is_err());
        }
        assert!(Plan::build(&rows[..1], root).is_err());
        assert!(Plan::build(&rows, Key { pid: 101, born: 1 }).is_err());
    }
}
