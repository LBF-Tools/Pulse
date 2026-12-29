use super::{Key, Row, View};
use std::collections::{HashMap, HashSet};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    List,
    Tree,
    Apps,
}

// Group indices start AFTER the last real row. View::row and commands
// always resolve against snapshot.rows alone, never a synthetic PID.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Identity {
    Process(Key),
    // A row without a creation time is only identifiable within this scan.
    // Sorting it or opening a menu must not make its PID a lasting identity.
    Unverified(u32, std::time::Instant),
    App(String),
}

#[derive(Default)]
struct Node {
    parent: Option<usize>,
    depth: usize,
    branch: bool,
    open: bool,
    search_branch: Option<bool>,
    matches_filter: bool,
    last_child: bool,
}
#[derive(Default)]
pub(super) struct Hierarchy {
    nodes: Vec<Node>,
    pub(super) groups: Vec<Row>,
    representatives: Vec<Key>,
    closed: HashSet<Key>,
    folded_matches: HashSet<Identity>,
    query: String,
    opened: HashSet<String>,
    pub(super) group_ranks: HashMap<String, usize>,
}
pub(crate) fn is_parent(parent: Key, child: &Row) -> bool {
    parent.pid == child.parent && parent.born != 0 && parent.born < child.key.born
}

impl Hierarchy {
    pub(super) fn build(&mut self, mode: Mode, rows: &[Row]) {
        self.nodes.clear();
        self.groups.clear();
        self.representatives.clear();
        if mode == Mode::List {
            return;
        }
        self.nodes.resize_with(rows.len(), Node::default);
        match mode {
            Mode::Tree => {
                let pids: HashMap<_, _> = rows
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (r.key.pid, i))
                    .collect();
                self.closed
                    .retain(|k| pids.get(&k.pid).is_some_and(|&i| rows[i].key == *k));
                for (i, child) in rows.iter().enumerate() {
                    let Some(&p) = pids.get(&child.parent) else {
                        continue;
                    };
                    let parent = rows[p].key;
                    // Strict birth order excludes cycles, self-parenting, unknown
                    // timestamps and a reassigned PID after the old parent exited.
                    if is_parent(parent, child) {
                        self.nodes[i].parent = Some(p);
                        self.nodes[p].branch = true;
                        self.nodes[p].open = !self.closed.contains(&parent);
                    }
                }
            }
            Mode::Apps => {
                let mut by_name = HashMap::<&str, Vec<usize>>::new();
                for (i, r) in rows.iter().enumerate() {
                    by_name.entry(&r.search).or_default().push(i);
                }
                self.opened
                    .retain(|name| by_name.contains_key(name.as_str()));
                for (name, members) in by_name {
                    if members.len() < 2 {
                        continue;
                    }
                    let index = self.nodes.len();
                    self.nodes.push(Node {
                        branch: true,
                        open: self.opened.contains(name),
                        ..Default::default()
                    });
                    self.representatives.push(rows[members[0]].key);
                    let mut summary = Row {
                        name: format!("{}  ({})", rows[members[0]].name, members.len()),
                        search: name.to_owned(),
                        cpu: Some(0.),
                        memory: Some(0),
                        io: Some([0, 0]),
                        ticks: Some(0),
                        details: Some(super::Details {
                            handles: 0,
                            private_bytes: 0,
                            session: 0,
                        }),
                        ..Default::default()
                    };
                    for i in members {
                        self.nodes[i].parent = Some(index);
                        let row = &rows[i];
                        summary.hung |= row.hung;
                        summary.pinned |= row.pinned;
                        summary.threads = summary.threads.saturating_add(row.threads);
                        summary.ticks = summary
                            .ticks
                            .zip(row.ticks)
                            .and_then(|(a, b)| a.checked_add(b));
                        summary.io = summary.io.zip(row.io).and_then(|(a, b)| {
                            Some([a[0].checked_add(b[0])?, a[1].checked_add(b[1])?])
                        });
                        summary.details = summary.details.zip(row.details).and_then(|(a, b)| {
                            Some(super::Details {
                                handles: a.handles.checked_add(b.handles)?,
                                private_bytes: a.private_bytes.checked_add(b.private_bytes)?,
                                // Group headers cannot be inspected as a process.
                                session: 0,
                            })
                        });
                        summary.cpu = summary.cpu.zip(row.cpu).map(|(a, b)| a + b);
                        summary.memory = summary
                            .memory
                            .zip(row.memory)
                            .and_then(|(a, b)| a.checked_add(b));
                        // Member peaks occur at different instants. Show the highest
                        // observed member peak, never a sum of unrelated spikes.
                        if row.peak > summary.peak {
                            summary.peak = row.peak;
                        }
                    }
                    self.groups.push(summary);
                }
            }
            Mode::List => unreachable!(),
        }
    }

    // The input is globally sorted. Distribute it into sibling lists in that
    // same order, then traverse iteratively even for very deep process chains.
    pub(super) fn preorder(&mut self, sorted: &mut Vec<usize>) {
        if self.nodes.is_empty() {
            return;
        }
        let mut children = vec![Vec::new(); self.nodes.len()];
        let mut stack = Vec::new();
        for i in sorted.drain(..).rev() {
            if let Some(p) = self.nodes[i].parent {
                children[p].push(i)
            } else {
                stack.push(i)
            }
        }
        while let Some(i) = stack.pop() {
            if let Some(p) = self.nodes[i].parent {
                self.nodes[i].depth = self.nodes[p].depth + 1;
            }
            sorted.push(i);
            stack.append(&mut children[i]);
        }
    }

    pub(super) fn project(
        &mut self,
        rows: &[Row],
        sorted: &[usize],
        out: &mut Vec<usize>,
        query: &str,
        mut matches: impl FnMut(usize) -> bool,
    ) -> usize {
        if self.query != query {
            self.folded_matches.clear();
            self.query = query.to_string();
        }
        let filtering = !query.is_empty();
        let mut count = rows.len();
        let mut include = vec![!filtering; self.nodes.len()];
        if filtering {
            count = 0;
            for &i in sorted.iter().rev() {
                let hit = matches(i);
                self.nodes[i].matches_filter = hit;
                count += usize::from(hit);
                let parent = self.nodes[i].parent;
                self.nodes[i].search_branch = include[i].then(|| {
                    let id = if i < rows.len() {
                        Identity::Process(rows[i].key)
                    } else {
                        Identity::App(self.groups[i - rows.len()].search.clone())
                    };
                    !self.folded_matches.contains(&id)
                });
                if include[i] || hit {
                    include[i] = true;
                    if let Some(p) = parent {
                        include[p] = true;
                    }
                }
            }
        }
        let mut skip = None;
        let mut previous = vec![None::<usize>; self.nodes.len()];
        for &i in sorted {
            let n = &self.nodes[i];
            if !include[i] || skip.is_some_and(|level| n.depth > level) {
                continue;
            }
            out.push(i);
            let closed = if filtering {
                n.search_branch == Some(false)
            } else {
                n.branch && !n.open
            };
            skip = closed.then_some(n.depth);
            if let Some(p) = n.parent {
                if let Some(sibling) = previous[p].replace(i) {
                    self.nodes[sibling].last_child = false;
                }
                self.nodes[i].last_child = true;
            }
        }
        count
    }
}

impl View {
    pub fn display(&self, pos: usize) -> Option<&Row> {
        let i = *self.order.get(pos)?;
        let rows = &self.snap.as_ref()?.rows;
        if i < rows.len() {
            rows.get(i)
        } else {
            self.hierarchy.groups.get(i - rows.len())
        }
    }
    // Only the icon loader uses a representative. Actions still require row().
    pub fn icon_key(&self, pos: usize) -> Option<Key> {
        let i = *self.order.get(pos)?;
        let rows = &self.snap.as_ref()?.rows;
        if let Some(row) = rows.get(i) {
            Some(row.key)
        } else {
            self.hierarchy.representatives.get(i - rows.len()).copied()
        }
    }
    pub fn process_identity(&self, key: Key) -> Option<Identity> {
        Some(if key.born == 0 {
            Identity::Unverified(key.pid, self.snap.as_ref()?.at)
        } else {
            Identity::Process(key)
        })
    }
    pub fn identity(&self, pos: usize) -> Option<Identity> {
        if let Some(r) = self.row(pos) {
            self.process_identity(r.key)
        } else {
            self.display(pos).map(|r| Identity::App(r.search.clone()))
        }
    }
    pub fn find(&self, id: &Identity) -> Option<usize> {
        match id {
            Identity::Process(k) if k.born != 0 => self.locate(*k),
            Identity::Unverified(pid, at) if self.snap.as_ref()?.at == *at => {
                self.locate(Key { pid: *pid, born: 0 })
            }
            Identity::Process(_) | Identity::Unverified(..) => None,
            Identity::App(name) => (0..self.order.len()).find(|&i| {
                self.row(i).is_none() && self.display(i).is_some_and(|r| r.search == *name)
            }),
        }
    }
    pub fn depth(&self, pos: usize) -> usize {
        self.tree_depth(pos).min(12)
    }
    pub fn tree_depth(&self, pos: usize) -> usize {
        self.order
            .get(pos)
            .and_then(|&i| self.hierarchy.nodes.get(i))
            .map_or(0, |n| n.depth)
    }
    pub fn branch(&self, pos: usize) -> Option<bool> {
        let n = self.hierarchy.nodes.get(*self.order.get(pos)?)?;
        if self.filter.is_empty() {
            n.branch.then_some(n.open)
        } else {
            n.search_branch
        }
    }
    // Resolve against the whole current snapshot, including filtered and folded rows.
    pub fn process_parent(&self, pos: usize) -> Option<Key> {
        let child = self.row(pos)?;
        self.snap
            .as_ref()?
            .rows
            .iter()
            .find(|row| is_parent(row.key, child))
            .map(|r| r.key)
    }
    pub fn parent_position(&self, pos: usize) -> Option<usize> {
        let p = self.hierarchy.nodes.get(*self.order.get(pos)?)?.parent?;
        self.order.iter().position(|&i| i == p)
    }
    pub fn check_windows(&self) -> bool {
        self.mode == Mode::Apps
            || self
                .filter
                .split_whitespace()
                .any(|token| token == "is:hung")
    }
    pub fn label(&self, pos: usize, col: usize) -> String {
        let Some(r) = self.display(pos) else {
            return String::new();
        };
        if col == 1 && self.row(pos).is_none() {
            return "—".into();
        }
        if matches!(
            col,
            super::memory::RAM_CHANGE | super::memory::PRIVATE_CHANGE
        ) {
            return self.memory_change(pos, col).label();
        }
        if col != 0 {
            return r.label(col);
        }
        let pin = if r.pinned { "★  " } else { "" };
        let status = if r.hung && self.check_windows() {
            "  ·  Not responding"
        } else {
            ""
        };
        if self.mode == Mode::List {
            return if status.is_empty() && pin.is_empty() {
                r.name.clone()
            } else {
                format!("{pin}{}{status}", r.name)
            };
        }
        let marker = self.marker(pos);
        format!(
            "{}{marker}{pin}{}{status}",
            "\u{2003}".repeat(self.depth(pos)),
            r.name
        )
    }
    pub fn marker(&self, pos: usize) -> &'static str {
        match self.branch(pos) {
            Some(true) => "▼  ",
            Some(false) => "▶  ",
            None if self.depth(pos) > 0 => {
                if self.hierarchy.nodes[self.order[pos]].last_child {
                    "└─ "
                } else {
                    "├─ "
                }
            }
            None => "\u{2003} ",
        }
    }
    fn set_open(&mut self, i: usize, open: bool) {
        let rows = &self.snap.as_ref().unwrap().rows;
        let h = &mut self.hierarchy;
        h.nodes[i].open = open;
        if i < rows.len() {
            let k = rows[i].key;
            if open {
                h.closed.remove(&k);
            } else {
                h.closed.insert(k);
            }
        } else {
            let name = &h.groups[i - rows.len()].search;
            if open {
                h.opened.insert(name.clone());
            } else {
                h.opened.remove(name);
            }
        }
    }
    pub fn toggle(&mut self, pos: usize) {
        if let Some(open) = self.branch(pos) {
            if self.filter.is_empty() {
                self.set_open(self.order[pos], !open);
            } else if let Some(id) = self.identity(pos) {
                if open {
                    self.hierarchy.folded_matches.insert(id);
                } else {
                    self.hierarchy.folded_matches.remove(&id);
                }
            }
            self.refilter();
        }
    }
    pub fn reveal(&mut self, key: Key) {
        if self.mode == Mode::List || !self.filter.is_empty() {
            return;
        }
        let Some(mut i) = self
            .snap
            .as_ref()
            .and_then(|s| s.rows.iter().position(|r| r.key == key))
        else {
            return;
        };
        let mut changed = false;
        while let Some(p) = self.hierarchy.nodes[i].parent {
            if !self.hierarchy.nodes[p].open {
                self.set_open(p, true);
                changed = true;
            }
            i = p;
        }
        if changed {
            self.refilter();
        }
    }
    // The projection has already tested each row. Ancestors and synthetic
    // group headings can be visible even when only their children matched.
    pub fn is_match(&self, pos: usize) -> bool {
        self.order.get(pos).is_some_and(|&i| {
            self.mode == Mode::List
                || self.filter.is_empty()
                || self.hierarchy.nodes[i].matches_filter
        })
    }
    pub fn first_match(&self) -> Option<usize> {
        (0..self.order.len())
            .find(|&i| self.is_match(i))
            .or_else(|| (!self.order.is_empty()).then_some(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Snapshot;
    use std::time::Instant;
    fn entry(pid: u32, parent: u32, born: u64, name: &str) -> Row {
        Row {
            key: Key { pid, born },
            name: name.into(),
            search: name.to_lowercase(),
            parent,
            cpu: Some(1.5),
            memory: Some(800),
            threads: 2,
            peak: Some(5.0),
            ..Default::default()
        }
    }
    fn make(mode: Mode, rows: Vec<Row>) -> View {
        let mut view = View {
            mode,
            sort: 1,
            desc: false,
            snap: Some(Snapshot {
                rows,
                cpu: None,
                ram: None,
                at: Instant::now(),
                fallback: false,
            }),
            ..Default::default()
        };
        view.rebuild();
        view
    }
    #[test]
    fn missing_creation_time_limits_selection_to_one_snapshot() {
        for mode in [Mode::List, Mode::Tree, Mode::Apps] {
            let mut v = make(
                mode,
                vec![entry(10, 0, 0, "a.exe"), entry(20, 0, 2, "b.exe")],
            );
            let id = v.identity(0).unwrap();
            let verified = v.identity(1).unwrap();
            assert_eq!(v.find(&Identity::Process(Key { pid: 10, born: 0 })), None);
            v.desc = true;
            v.rebuild();
            assert_eq!(v.find(&id), Some(1));
            assert_eq!(v.find(&verified), Some(0));
            let snap = v.snap.as_mut().unwrap();
            snap.at += std::time::Duration::from_secs(1);
            v.rebuild();
            // Even the same executable name cannot establish continuity.
            assert_eq!(v.find(&id), None);
            assert_ne!(v.identity(1), Some(id));
            assert_eq!(v.find(&verified), Some(0));
            let next = v.identity(1).unwrap();
            v.snap.as_mut().unwrap().rows[0].key.born = 3;
            v.rebuild();
            assert_eq!(v.find(&next), None);
        }
    }
    #[test]
    fn file_filters_match_instances_and_keep_context() {
        use crate::model::FileField::*;
        let mut v = make(
            Mode::List,
            vec![
                entry(1, 0, 1, "same.exe"),
                entry(2, 1, 2, "same.exe"),
                entry(3, 0, 0, "system.exe"),
            ],
        );
        assert!(v.file_batch().is_none());
        v.filter = "company:".into();
        v.refilter();
        assert!(v.order.is_empty() && v.file_batch().is_none());
        v.filter = "company:  key works".into();
        v.refilter();
        let (_, batch) = v.file_batch().unwrap();
        assert_eq!(batch.len(), 2);
        let (a, b) = (batch[0], batch[1]);
        assert!(v.accept_files(
            Company,
            vec![(a, "orchid".into()), (b, "key works inc.".into())]
        ));
        v.refilter();
        assert_eq!(v.matches, 1);
        assert_eq!(v.row(0).unwrap().key, b);
        for mode in [Mode::Tree, Mode::Apps] {
            v.mode = mode;
            v.rebuild();
            assert_eq!(v.matches, 1);
            assert_eq!(v.order.len(), 2);
            assert_eq!(v.first_match(), Some(1));
            assert_eq!(v.row(1).unwrap().key, b);
        }
        v.filter = "company:orchid".into();
        v.refilter();
        assert!(v.file_batch().is_none());
        assert_eq!(v.row(v.first_match().unwrap()).unwrap().key, a);
        v.snap.as_mut().unwrap().rows[0].key.born = 90;
        v.rebuild();
        assert!(v.order.is_empty());
        assert_eq!(v.file_batch().unwrap().1, [Key { pid: 1, born: 90 }]);
        v.filter.clear();
        v.refilter();
        assert!(v.file_text.is_empty());
    }

    #[test]
    fn delayed_file_results_never_cross_fields_or_override_a_new_search() {
        use crate::model::FileField::*;
        let mut v = make(Mode::List, vec![entry(7, 0, 2, "example.exe")]);
        let key = v.row(0).unwrap().key;
        v.filter = r"path:c:\program files".into();
        v.refilter();
        assert!(!v.accept_files(Description, vec![(key, r"c:\program files".into())]));
        assert!(v.file_batch().is_some());
        assert!(v.accept_files(Path, vec![(key, r"c:\program files\test\a.exe".into())]));
        v.refilter();
        assert_eq!(v.matches, 1);
        v.filter = "desc:reader".into();
        v.refilter();
        assert_eq!(v.matches, 0);
        assert!(!v.accept_files(Description, vec![(key, String::new())]));
        assert!(v.file_batch().is_none());
        v.filter = "pid:7".into();
        v.refilter();
        assert!(!v.accept_files(Description, vec![(key, "reader".into())]));
        assert_eq!(v.matches, 1);
    }

    #[test]
    fn file_search_retries_unanswered_keys_and_finds_new_rows_before_the_cursor() {
        for mode in [Mode::List, Mode::Tree, Mode::Apps] {
            let mut v = make(
                mode,
                (1..=68)
                    .map(|p| entry(p, p - 1, p as u64, "app.exe"))
                    .collect(),
            );
            v.filter = "company:tool".into();
            v.refilter();
            let (field, first) = v.file_batch().unwrap();
            assert_eq!(v.file_batch().unwrap().1, first);
            v.accept_files(
                field,
                first.iter().skip(1).map(|&k| (k, String::new())).collect(),
            );
            let next = v.file_batch().unwrap().1;
            assert_eq!(next[0], first[0]);
            v.accept_files(
                field,
                next.into_iter().map(|k| (k, String::new())).collect(),
            );
            assert_eq!(v.file_batch().unwrap().1.len(), 5);
            v.snap.as_mut().unwrap().rows[0].key.born = 100;
            v.rebuild();
            let pending = v.file_batch().unwrap().1;
            assert_eq!(pending.len(), 6);
            assert_eq!(pending[0], Key { pid: 1, born: 100 });
            v.filter = "desc:reader".into();
            v.refilter();
            assert_eq!(v.file_batch().unwrap().1.len(), 32);
        }
    }

    #[test]
    fn file_search_limits_work_and_discards_departed_instances() {
        let mut v = make(
            Mode::List,
            (1..=195)
                .map(|p| entry(p, 0, p as u64, "app.exe"))
                .collect(),
        );
        v.filter = "desc:tool".into();
        v.refilter();
        let mut n = 0;
        while let Some((field, keys)) = v.file_batch() {
            assert!(keys.len() <= 32);
            n += keys.len();
            assert!(n <= 195);
            v.accept_files(
                field,
                keys.into_iter().map(|k| (k, "tool".into())).collect(),
            );
        }
        assert_eq!(n, 195);
        v.snap.as_mut().unwrap().rows.truncate(3);
        v.rebuild();
        assert_eq!(v.file_text.len(), 3);
        assert_eq!(v.matches, 3);
    }

    #[test]
    fn alerts_filter_individual_processes_and_preserve_tree_context() {
        let mut child = entry(2, 1, 2, "demo");
        child.cpu = Some(5.);
        child.memory = Some(64 << 20);
        let mut v = make(
            Mode::List,
            vec![entry(1, 0, 1, "demo"), child, entry(3, 1, 3, "demo")],
        );
        v.filter = "is:alert".into();
        v.refilter();
        assert_eq!(v.matches, 0);
        v.limits.cpu = Some(5);
        v.limits.memory_mib = Some(64);
        v.update_alerts();
        v.refilter();
        assert_eq!(v.alert_count, 1);
        assert_eq!(v.order, [1]);
        v.mode = Mode::Tree;
        v.rebuild();
        assert_eq!(v.order, [0, 1]);
        assert_eq!(v.matches, 1);
        v.mode = Mode::Apps;
        v.rebuild();
        assert_eq!(v.matches, 1);
        assert_eq!(v.row(1).unwrap().key.pid, 2);
        v.filter = "is:alert pid:3".into();
        v.refilter();
        assert_eq!(v.matches, 0);
        assert_eq!(v.alert_count, 1);
        // No limits supplied for an exit record.
        assert!(!super::super::filter::Query::parse("is:alert")
            .matches(&v.snap.as_ref().unwrap().rows[1]));
        v.snap.as_mut().unwrap().rows.remove(1);
        v.update_alerts();
        v.rebuild();
        assert_eq!(v.alert_count, 0);
    }

    #[test]
    fn pinned_list_respects_sort_filter_freeze_and_unpin() {
        let mut v = make(
            Mode::List,
            vec![
                entry(1, 0, 1, "a"),
                entry(2, 0, 2, "b"),
                entry(3, 0, 3, "c"),
            ],
        );
        v.set_frozen(true);
        assert_eq!(v.toggle_pin(2), Some(true));
        v.rebuild();
        assert_eq!(v.order, [2, 0, 1]);
        assert_eq!(v.toggle_pin(2), Some(true));
        v.rebuild();
        assert_eq!(v.order, [1, 2, 0]);
        v.filter = "is:pinned pid:3".into();
        v.refilter();
        assert_eq!(v.order, [2]);
        assert_eq!(v.toggle_pin(0), Some(false));
        v.rebuild();
        assert!(v.order.is_empty());
        v.filter.clear();
        v.set_frozen(false);
        v.desc = true;
        v.rebuild();
        assert_eq!(v.order, [1, 2, 0]);
        assert_eq!(v.toggle_pin(0), Some(false));
        v.rebuild();
        assert_eq!(v.order, [2, 1, 0]);
    }

    #[test]
    fn pins_require_creation_time_and_expire_on_exit_or_pid_reuse() {
        let mut v = make(
            Mode::List,
            vec![
                entry(1, 0, 0, "unknown"),
                entry(2, 0, 2, "b"),
                entry(3, 0, 3, "c"),
            ],
        );
        assert_eq!(v.toggle_pin(0), None);
        assert_eq!(v.toggle_pin(1), Some(true));
        assert_eq!(v.toggle_pin(2), Some(true));
        let mut rows = [entry(3, 0, 3, "c"), entry(2, 0, 4, "b")];
        v.apply_pins(&mut rows);
        assert!(rows[0].pinned && !rows[1].pinned);
        assert_eq!(v.pin_count(), 1);
        v.apply_pins(&mut []);
        assert_eq!(v.pin_count(), 0);
    }

    #[test]
    fn pin_filter_keeps_tree_context_and_cannot_pin_app_headers() {
        let mut v = make(
            Mode::List,
            vec![
                entry(1, 0, 1, "a"),
                entry(2, 1, 2, "a"),
                entry(3, 1, 3, "a"),
            ],
        );
        assert_eq!(v.toggle_pin(1), Some(true));
        v.mode = Mode::Tree;
        v.filter = "is:pinned".into();
        v.rebuild();
        assert_eq!(v.order, [0, 1]);
        assert_eq!(v.matches, 1);
        v.mode = Mode::Apps;
        v.rebuild();
        assert_eq!(v.matches, 1);
        assert!(v.display(0).unwrap().pinned);
        assert_eq!(v.toggle_pin(0), None);
        assert_eq!(v.row(1).unwrap().key.pid, 2);
    }

    #[test]
    fn incremental_search_matches_a_full_scan_after_each_edit() {
        let mut v = make(
            Mode::List,
            vec![
                entry(102, 0, 1, "Bröwser.exe"),
                entry(2, 0, 2, "service02.exe"),
                entry(82, 0, 3, "service.exe"),
                entry(920, 0, 4, "01234567890.exe"),
                entry(u32::MAX, 0, 5, "host.exe"),
            ],
        );
        for q in [
            "s",
            "se",
            "ser",
            "service0",
            "service02",
            "service",
            "brö",
            "bröw",
            "0",
            "02",
            "02.",
            "2",
            "20",
            "0",
            "01",
            "01234567890",
            "4294967295",
            "none",
            "none1",
            "none",
            "82",
            "82",
            "",
        ] {
            let before = v.order.clone();
            let had_query = !v.filter.is_empty();
            v.filter = q.into();
            let stable = v.refilter();
            let expected: Vec<_> = v
                .sorted
                .iter()
                .copied()
                .filter(|&i| {
                    let r = &v.snap.as_ref().unwrap().rows[i];
                    r.search.contains(q) || r.key.pid.to_string().contains(q)
                })
                .collect();
            assert_eq!(v.order, expected, "{q}");
            assert_eq!(v.matches, expected.len());
            assert_eq!(v.first_match(), (!expected.is_empty()).then_some(0));
            if stable {
                assert!(had_query && !q.is_empty());
                assert_eq!(before, expected);
            }
            if q == "ser" || q == "none1" {
                assert!(stable);
            }
        }
    }

    #[test]
    fn field_search_rechecks_exact_ids_and_thresholds_while_typing() {
        let mut v = make(
            Mode::List,
            vec![
                entry(12, 0, 1, "app host.exe"),
                entry(123, 12, 2, "app host.exe"),
                entry(1234, 12, 3, "service.exe"),
            ],
        );
        let rows = &mut v.snap.as_mut().unwrap().rows;
        rows[0].cpu = None;
        rows[1].cpu = Some(12.);
        rows[2].cpu = Some(2.);
        for (text, expected) in [
            ("pid", &[][..]),
            ("pid:1", &[]),
            ("pid:12", &[0]),
            ("pid:123", &[1]),
            ("cpu<1", &[]),
            ("cpu<10", &[2]),
            ("cpu>=2", &[1, 2]),
            ("cpu>=2 app", &[1]),
            ("parent:12", &[1, 2]),
            ("app host", &[0, 1]),
            ("12", &[0, 1, 2]),
        ] {
            v.filter = text.into();
            v.refilter();
            assert_eq!(v.order, expected, "{text}");
            assert_eq!(v.filter_kind, crate::model::FilterKind::Standard);
        }
        v.filter = "cpu>=5%".into();
        v.refilter();
        assert_eq!(v.order, [1]);
        let rows = &mut v.snap.as_mut().unwrap().rows;
        rows[1].cpu = Some(0.);
        rows[0].cpu = Some(10.);
        v.rebuild();
        assert_eq!(v.order, [0]);
    }

    #[test]
    fn search_navigation_skips_context_and_respects_folds() {
        for mode in [Mode::Tree, Mode::Apps] {
            let mut v = make(
                mode,
                vec![
                    entry(40, 0, 1, "root"),
                    entry(41, 40, 2, "helper"),
                    entry(42, 40, 3, "helper"),
                ],
            );
            v.filter = "helper".into();
            v.rebuild();
            let step = |v: &View, current, backwards| {
                super::super::next_match(v.order.len(), current, backwards, |i| v.is_match(i))
            };
            assert_eq!(step(&v, None, false), Some(1));
            assert_eq!(step(&v, None, true), Some(2));
            assert_eq!(step(&v, Some(2), false), Some(1));
            assert_eq!(step(&v, Some(1), true), Some(2));
            v.toggle(0);
            assert_eq!(step(&v, None, false), None);
            v.toggle(0);
            v.filter = "pid:42".into();
            v.refilter();
            assert_eq!(step(&v, Some(1), false), Some(1));
            assert_eq!(v.row(1).unwrap().key.pid, 42);
        }
    }

    #[test]
    fn resource_queries_preserve_context_in_both_hierarchies() {
        let mut v = make(
            Mode::Tree,
            vec![
                entry(40, 0, 1, "root"),
                entry(41, 40, 2, "helper"),
                entry(42, 40, 3, "helper"),
            ],
        );
        v.snap.as_mut().unwrap().rows[2].memory = Some(1 << 30);
        v.filter = "helper mem>=1gib".into();
        v.rebuild();
        assert_eq!(v.order, [0, 2]);
        assert_eq!(v.matches, 1);
        assert_eq!(v.first_match(), Some(1));
        v.mode = Mode::Apps;
        v.rebuild();
        assert_eq!(v.order, [3, 2]);
        assert_eq!(v.first_match(), Some(1));
        assert_eq!(v.matches, 1);
        assert!(v.row(0).is_none());
        assert_eq!(v.process_parent(1), Some(Key { pid: 40, born: 1 }));
    }

    #[test]
    fn parent_jump_checks_birth_and_reveals_folded_ancestors() {
        let mut v = make(
            Mode::Tree,
            vec![
                entry(40, 0, 1, "root"),
                entry(41, 40, 2, "parent"),
                entry(42, 41, 3, "child"),
            ],
        );
        v.toggle(0);
        v.mode = Mode::List;
        v.filter = "pid:42".into();
        v.rebuild();
        let target = v.process_parent(0).unwrap();
        assert_eq!(target, Key { pid: 41, born: 2 });
        v.mode = Mode::Tree;
        v.filter.clear();
        v.rebuild();
        assert_eq!(v.locate(target), None);
        v.reveal(target);
        assert_eq!(v.locate(target), Some(1));
        for born in [0, 3, 5] {
            v.snap.as_mut().unwrap().rows[1].key.born = born;
            v.rebuild();
            assert_eq!(
                v.process_parent(v.locate(Key { pid: 42, born: 3 }).unwrap()),
                None
            );
        }
    }

    #[test]
    fn new_snapshot_and_mode_changes_discard_search_candidates() {
        let mut v = make(
            Mode::List,
            vec![entry(50, 0, 1, "parent"), entry(10, 50, 2, "child")],
        );
        v.filter = "ch".into();
        v.refilter();
        assert_eq!(v.order, [1]);
        let rows = &mut v.snap.as_mut().unwrap().rows;
        rows.swap(0, 1);
        rows.push(entry(20, 50, 3, "child"));
        v.rebuild();
        assert_eq!(v.order, [0, 2]);
        v.mode = Mode::Tree;
        v.rebuild();
        assert_eq!(v.order, [1, 0, 2]);
        v.mode = Mode::Apps;
        v.rebuild();
        assert_eq!(v.matches, 2);
        assert!(v.row(0).is_none());
        v.mode = Mode::List;
        v.desc = true;
        v.rebuild();
        assert_eq!(v.order, [2, 0]);
    }

    #[test]
    fn frozen_groups_keep_hidden_members_and_append_newcomers_in_sort_order() {
        let mut v = make(
            Mode::Apps,
            vec![
                entry(40, 0, 1, "work"),
                entry(50, 0, 2, "work"),
                entry(30, 0, 3, "old"),
            ],
        );
        v.set_frozen(true);
        v.filter = "old".into();
        v.refilter();
        v.snap.as_mut().unwrap().rows = vec![
            entry(50, 0, 4, "work"), // PID reused
            entry(25, 0, 6, "work"),
            entry(40, 0, 1, "work"),
            entry(20, 0, 5, "new"),
        ];
        v.rebuild();
        assert!(v.order.is_empty());
        v.filter.clear();
        v.refilter();
        assert_eq!(v.identity(0), Some(Identity::App("work".into())));
        v.toggle(0);
        assert_eq!(v.order, [4, 2, 1, 0, 3]);
        v.snap.as_mut().unwrap().rows.reverse();
        v.rebuild();
        assert_eq!(v.order, [4, 1, 2, 3, 0]);
    }

    #[test]
    fn tree_preserves_context_and_independent_search_folds() {
        let mut v = make(
            Mode::Tree,
            vec![
                entry(60, 0, 1, "root"),
                entry(17, 60, 2, "branch"),
                entry(3, 17, 3, "leaf"),
                entry(90, 60, 4, "other"),
            ],
        );
        assert_eq!(v.order, [0, 1, 2, 3]);
        assert_eq!(v.parent_position(2), Some(1));
        v.toggle(0);
        assert_eq!(v.order, [0]);
        v.filter = "leaf".into();
        v.refilter();
        assert_eq!(v.order, [0, 1, 2]);
        assert_eq!(v.matches, 1);
        assert_eq!(v.first_match(), Some(2));
        v.toggle(1);
        v.rebuild();
        assert_eq!(v.order, [0, 1]);
        v.filter.clear();
        v.refilter();
        assert_eq!(v.order, [0]);
        v.toggle(0);
        assert_eq!(v.order, [0, 1, 2, 3]);
        v.desc = true;
        v.rebuild();
        assert_eq!(v.order, [0, 3, 1, 2]);
    }
    #[test]
    fn orphan_reuse_and_cycle_never_hide_a_process() {
        let v = make(
            Mode::Tree,
            vec![
                entry(7, 8, 1, "a"),
                entry(8, 7, 2, "b"),
                entry(9, 9, 3, "self"),
                entry(10, 999, 4, "lost"),
                entry(11, 8, 0, "unknown"),
                entry(12, 8, 2, "tie"),
            ],
        );
        assert_eq!(v.order.len(), 6);
        assert_eq!(v.parent_position(0), None);
        assert_eq!(v.parent_position(1), Some(0));
        for pos in 2..6 {
            assert_eq!(v.parent_position(pos), None);
        }
    }
    #[test]
    fn hang_status_propagates_to_group_and_clears_on_recovery() {
        let first = entry(10, 1, 1, "Work.exe");
        let mut second = entry(12, 1, 2, "work.exe");
        second.hung = true;
        let mut v = make(Mode::Apps, vec![first, second]);
        assert!(v.label(0, 0).contains("Not responding"));
        v.toggle(0);
        assert_eq!((1..=2).filter(|&i| v.display(i).unwrap().hung).count(), 1);
        v.snap.as_mut().unwrap().rows[1].hung = false;
        v.rebuild();
        assert!(!v.label(0, 0).contains("Not responding"));
    }

    #[test]
    fn group_icon_tracks_a_live_member_across_rebuilds() {
        let first = entry(10, 1, 1, "Work.exe");
        let second = entry(12, 1, 2, "work.exe");
        let (a, b) = (first.key, second.key);
        let mut v = make(Mode::Apps, vec![first, second, entry(14, 1, 3, "work.exe")]);
        assert_eq!(v.icon_key(0), Some(a));
        assert!(v.row(0).is_none());
        v.snap.as_mut().unwrap().rows.remove(0);
        v.rebuild();
        assert_eq!(v.icon_key(0), Some(b));
        assert!(v.row(0).is_none());
        v.toggle(0);
        assert_eq!(v.icon_key(1), Some(b));
        assert_eq!(v.icon_key(3), None);
    }
    #[test]
    fn apps_aggregate_and_never_expose_a_synthetic_target() {
        let mut v = make(
            Mode::Apps,
            vec![entry(10, 1, 1, "Work.exe"), entry(12, 1, 2, "work.EXE")],
        );
        assert_eq!(v.order.len(), 1);
        assert!(v.row(0).is_none());
        assert_eq!(v.identity(0), Some(Identity::App("work.exe".into())));
        for row in &mut v.snap.as_mut().unwrap().rows {
            row.io = Some([1000, 3]);
            row.ticks = Some(125);
            row.details = Some(crate::model::Details {
                handles: 8,
                private_bytes: 900,
                session: 1,
            });
        }
        v.rebuild();
        let group = v.display(0).unwrap();
        assert_eq!(group.io, Some([2000, 6]));
        assert_eq!(group.ticks, Some(250));
        assert_eq!(group.details.unwrap().handles, 16);
        assert_eq!(group.details.unwrap().private_bytes, 1800);
        assert!(!group.actionable());
        assert_eq!(
            (group.memory, group.cpu, group.threads, group.peak),
            (Some(1600), Some(3.), 4, Some(5.))
        );
        v.toggle(0);
        v.rebuild();
        assert_eq!(v.order.len(), 3);
        let key = v.row(2).unwrap().key;
        v.filter = "12".into();
        v.refilter();
        assert_eq!(v.matches, 1);
        assert_eq!(v.locate(key), Some(1));
        assert_eq!(v.display(0).unwrap().threads, 4);
        v.snap.as_mut().unwrap().rows[0].memory = None;
        v.snap.as_mut().unwrap().rows[0].io = None;
        v.rebuild();
        assert_eq!(v.display(0).unwrap().io, None);
        v.rebuild();
        assert_eq!(v.display(0).unwrap().memory, None);
        let id = v.identity(0).unwrap();
        v.snap.as_mut().unwrap().rows.remove(0);
        v.rebuild();
        assert_eq!(v.find(&id), None);
        assert_eq!(v.locate(key), Some(0));
    }
    #[test]
    fn long_chain_uses_bounded_indentation_and_iterative_walk() {
        let rows = (1..=5000)
            .rev()
            .map(|i| entry(i, i - 1, u64::from(i), "child"))
            .collect();
        let mut v = make(Mode::Tree, rows);
        assert_eq!(v.order.len(), 5000);
        assert_eq!(v.depth(4999), 12);
        v.toggle(0);
        assert_eq!(v.order.len(), 1);
        v.reveal(Key {
            pid: 5000,
            born: 5000,
        });
        assert_eq!(v.order.len(), 5000);
    }
}
