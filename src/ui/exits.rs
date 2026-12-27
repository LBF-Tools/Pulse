use super::*;
use crate::model::exits::{Exit, ExitList};

pub(super) const HEADERS: [&str; 6] = [
    "Process name",
    "PID",
    "Last seen",
    "Working set",
    "Last CPU",
    "Peak CPU",
];

pub(super) struct Review {
    pub list: ExitList,
    search: String,
    selection: Option<Identity>,
    anchor: Option<Identity>,
    expanded: bool,
    focus_edit: bool,
    order: Vec<usize>,
}

impl App {
    pub(super) fn query(&self) -> &str {
        self.review
            .as_ref()
            .map_or(&self.view.filter, |r| &r.list.filter)
    }
    pub(super) fn table_sort(&self) -> (usize, bool) {
        self.review
            .as_ref()
            .map_or((self.view.sort, self.view.desc), |r| {
                (r.list.sort, r.list.desc)
            })
    }
    pub(super) fn table_len(&self) -> usize {
        self.review
            .as_ref()
            .map_or(self.view.order.len(), |r| r.list.len())
    }
    pub(super) fn exit_at(&self, pos: usize) -> Option<&Exit> {
        self.review.as_ref()?.list.get(&self.exits, pos)
    }
    pub(super) unsafe fn exit_key(&self) -> Option<Key> {
        self.exit_at(self.table_position()?).map(|e| e.row.key)
    }
    pub(super) unsafe fn show_exits(&mut self) {
        if self.review.is_some() || self.watch.is_some() || self.busy || self.paused {
            return;
        }
        let top = send(self.list, LVM_GETTOPINDEX, 0, 0) as usize;
        let saved = Review {
            list: ExitList::default(),
            search: text(self.edit),
            selection: self.selected_id(),
            anchor: self.view.identity(top),
            expanded: self.expanded,
            focus_edit: GetFocus() == self.edit,
            order: self.column_order(),
        };
        self.select(None);
        self.review = Some(saved);
        self.sync_window_checks();
        self.expanded = false;
        self.notice = None;
        self.exits.expire(Instant::now());
        self.switch_table(true, "", &[]);
        self.project_exits(None, true);
        SetFocus(self.edit);
    }

    pub(super) unsafe fn close_exits(&mut self) {
        let Some(saved) = self.review.take() else {
            return;
        };
        self.select(None);
        self.sync_window_checks();
        self.expanded = saved.expanded;
        self.notice = None;
        self.switch_table(false, &saved.search, &saved.order);
        self.restore_list(saved.selection, saved.anchor, saved.focus_edit);
    }

    pub(super) unsafe fn restore_list(
        &mut self,
        selection: Option<Identity>,
        anchor: Option<Identity>,
        focus_edit: bool,
    ) {
        if let Some(Identity::Process(key)) = &selection {
            self.view.reveal(*key);
        }
        self.lookup_files();
        let selected = selection.as_ref().and_then(|id| self.view.find(id));
        let anchor = anchor.as_ref().and_then(|id| self.view.find(id));
        send(self.list, LVM_SETITEMCOUNT, self.view.order.len(), 0);
        self.select(selected);
        if let Some(pos) = anchor.or(selected) {
            send(self.list, LVM_ENSUREVISIBLE, pos, 0);
            let mut r = RECT::default();
            if anchor.is_some() && send(self.list, LVM_GETITEMRECT, pos, ptr(&mut r)) != 0 {
                let top = send(self.list, LVM_GETTOPINDEX, 0, 0);
                send(
                    self.list,
                    LVM_SCROLL,
                    0,
                    (pos as isize - top) * (r.bottom - r.top) as isize,
                );
            }
        }
        SetFocus(if focus_edit { self.edit } else { self.list });
        self.sync();
    }

    unsafe fn switch_table(&mut self, history: bool, search: &str, order: &[usize]) {
        for id in [LIST, TREE, APPS] {
            ShowWindow(self.c(id), if history { SW_HIDE } else { SW_SHOWNA });
        }
        ShowWindow(self.c(BACK), SW_HIDE);
        SetWindowTextW(
            self.h,
            if history {
                w!("Pulse — Recent exits")
            } else {
                w!("Pulse — Task Manager")
            },
        );
        self.restore_search_hint();
        control_label(
            self.h,
            TABLE,
            if history {
                w!("Recent exits")
            } else {
                w!("Processes")
            },
        );
        SetWindowTextW(self.edit, wide(search).as_ptr());
        self.read_search();
        self.install_columns(order);
    }

    pub(super) unsafe fn project_exits(&mut self, selection: Option<Key>, reset: bool) {
        let Some(review) = &mut self.review else {
            return;
        };
        review.list.rebuild(&self.exits);
        let count = review.list.len();
        let pos = selection.and_then(|k| review.list.find(&self.exits, k));
        if send(self.list, LVM_GETITEMCOUNT, 0, 0) as usize != count {
            send(self.list, LVM_SETITEMCOUNT, count, LVSICF_NOSCROLL as isize);
        }
        if self.table_position() != pos {
            self.select(pos);
        }
        if reset && count != 0 {
            send(self.list, LVM_ENSUREVISIBLE, 0, 0);
        }
        InvalidateRect(self.list, null(), 1);
        self.sync();
    }

    // "Last seen" advances on the existing UI timer even at a five-second
    // sampling interval. Never request another process snapshot for this.
    pub(super) unsafe fn refresh_ages(&self) {
        if self.table_len() == 0 {
            return;
        }
        let mut column = self.columns[2];
        if self.theme.contrast || column.right <= column.left {
            InvalidateRect(self.list, null(), 0);
            return;
        }
        column.top = column.bottom;
        column.bottom = self.height;
        InvalidateRect(self.list, &column, 0);
    }

    pub(super) unsafe fn clear_exits(&mut self) {
        self.exits.clear();
        if self.review.is_some() {
            self.project_exits(None, true);
        }
    }

    pub(super) unsafe fn copy_exit(&mut self, only_pid: bool) {
        let Some(exit) = self.table_position().and_then(|i| self.exit_at(i)) else {
            return;
        };
        let row = &exit.row;
        let value = if only_pid {
            row.key.pid.to_string()
        } else {
            format!(
                "{}  ·  PID {}  ·  Last seen {}  ·  Working set {}  ·  Last CPU {}  ·  Peak CPU {}",
                row.name,
                row.key.pid,
                exit.label(2, Instant::now()),
                row.label(3),
                row.label(2),
                row.label(5)
            )
        };
        self.copy(
            &value,
            if only_pid {
                "Process ID copied."
            } else {
                "Exit summary copied."
            },
        );
        InvalidateRect(self.h, null(), 0);
    }
}
