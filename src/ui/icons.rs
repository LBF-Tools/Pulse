use super::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{
    mpsc::{self, Receiver, SyncSender},
    Arc, Weak,
};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

const LIMIT: usize = 256;
const IN_FLIGHT: usize = 48;
pub(super) const READY: u32 = WM_APP + 5;
struct Icon(usize);
impl Drop for Icon {
    fn drop(&mut self) {
        unsafe {
            DestroyIcon(self.0 as HICON);
        }
    }
}
type Loaded = Option<Arc<Icon>>;
pub(super) struct Icons {
    start: Option<Box<dyn FnOnce() + Send>>,
    send: SyncSender<Key>,
    replies: Receiver<(Key, Loaded)>,
    pending: HashSet<Key>,
    entries: HashMap<Key, Loaded>,
    order: VecDeque<Key>,
}
fn drive(path: &str) -> Option<[u16; 4]> {
    let b = path.as_bytes();
    if b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'\\' {
        return None;
    }
    Some([b[0] as u16, 58, 92, 0])
}
fn extract(path: &str) -> Loaded {
    let drive = drive(path)?;
    unsafe {
        // DRIVE_FIXED. Do not query shell extensions, UNC paths or mapped drives.
        if GetDriveTypeW(drive.as_ptr()) != 3 {
            return None;
        }
        let mut h = null_mut();
        let n = PrivateExtractIconsW(wide(path).as_ptr(), 0, 32, 32, &mut h, null_mut(), 1, 0);
        if n == 1 && !h.is_null() {
            Some(Arc::new(Icon(h as usize)))
        } else {
            None
        }
    }
}
impl Icons {
    pub fn new(window: HWND) -> Self {
        let address = window as usize;
        let (send, requests) = mpsc::sync_channel::<Key>(IN_FLIGHT);
        let (finished, replies) = mpsc::channel();
        let start = Box::new(move || {
            let mut paths: HashMap<String, Weak<Icon>> = HashMap::new();
            while let Ok(first) = requests.recv() {
                for key in std::iter::once(first)
                    .chain(requests.try_iter())
                    .take(IN_FLIGHT)
                {
                    let loaded = actions::path(key).ok().and_then(|path| {
                        if let Some(shared) = paths.get(&path).and_then(Weak::upgrade) {
                            return Some(shared);
                        }
                        let icon = extract(&path)?;
                        if paths.len() >= LIMIT {
                            paths.retain(|_, v| v.strong_count() > 0);
                        }
                        paths.insert(path, Arc::downgrade(&icon));
                        Some(icon)
                    });
                    if finished.send((key, loaded)).is_err() {
                        return;
                    }
                }
                unsafe {
                    PostMessageW(address as HWND, READY, 0, 0);
                }
            }
        });
        Self {
            start: Some(start),
            send,
            replies,
            pending: HashSet::new(),
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }
    fn collect(&mut self) -> Option<Vec<Key>> {
        let mut loaded = None;
        while let Ok((key, value)) = self.replies.try_recv() {
            let changes = loaded.get_or_insert_with(Vec::new);
            if value.is_some() {
                changes.push(key);
            }
            self.pending.remove(&key);
            if self.order.len() >= LIMIT {
                if let Some(k) = self.order.pop_front() {
                    self.entries.remove(&k);
                }
            }
            self.entries.insert(key, value);
            self.order.push_back(key);
        }
        loaded
    }
    fn needs_paint(&self, key: Key, loaded: &[Key]) -> bool {
        // If the queue was full during scrolling, a visible placeholder
        // may still need its first request even when all replies failed.
        loaded.contains(&key)
            || (key.born != 0 && !self.entries.contains_key(&key) && !self.pending.contains(&key))
    }
    pub fn get(&mut self, key: Key, control: &mpsc::Sender<Control>) -> Option<HICON> {
        if let Some(value) = self.entries.get(&key) {
            return value.as_ref().map(|v| v.0 as HICON);
        }
        if key.born != 0
            && self.pending.len() < IN_FLIGHT
            && !self.pending.contains(&key)
            && self.send.try_send(key).is_ok()
        {
            // The bounded queue can accept its first batch before the worker
            // exists. Monitor-only and high-contrast sessions need no loader.
            if let Some(start) = self.start.take() {
                let _ = control.send(Control::StartIcons(start));
            }
            self.pending.insert(key);
        }
        None
    }
}
impl App {
    pub(super) unsafe fn refresh_icons(&mut self) {
        let Some(loaded) = self.icons.collect() else {
            return;
        };
        if self.theme.contrast || self.review.is_some() || self.panel.is_some() {
            return;
        }
        // Resolve positions against the current view. A search, sort or
        // grouping change can move the requester while extraction runs.
        let first = send(self.list, LVM_GETTOPINDEX, 0, 0) as usize;
        let page = send(self.list, LVM_GETCOUNTPERPAGE, 0, 0).max(0) as usize + 2;
        let col = self.columns[0];
        for i in first..(first + page).min(self.view.order.len()) {
            let Some(key) = self.view.icon_key(i) else {
                continue;
            };
            if !self.icons.needs_paint(key, &loaded) {
                continue;
            }
            let mut r = RECT::default();
            if col.right <= col.left || send(self.list, LVM_GETITEMRECT, i, ptr(&mut r)) == 0 {
                send(self.list, LVM_REDRAWITEMS, i, i as isize);
            } else {
                r.left = col.left;
                r.right = col.right;
                InvalidateRect(self.list, &r, 0);
            }
        }
    }
}
#[test]
fn first_verified_icon_request_starts_the_loader_once() {
    let (control, commands) = mpsc::channel();
    let mut icons = Icons::new(null_mut());
    icons.get(Key { pid: 1, born: 0 }, &control);
    assert!(commands.try_recv().is_err());
    icons.get(Key { pid: 1, born: 1 }, &control);
    icons.get(Key { pid: 2, born: 1 }, &control);
    let start = commands.try_recv().unwrap();
    assert!(matches!(start, Control::StartIcons(_)));
    assert!(commands.try_recv().is_err());
    assert_eq!(icons.pending.len(), 2);
}

#[test]
fn icon_replies_only_refresh_new_images_and_skipped_requests() {
    let key = |born| Key { pid: 123, born };
    let (send, _requests) = mpsc::sync_channel(IN_FLIGHT);
    let (done, replies) = mpsc::channel();
    let mut icons = Icons {
        start: None,
        send,
        replies,
        pending: HashSet::from([key(1), key(2)]),
        entries: HashMap::new(),
        order: VecDeque::new(),
    };
    assert_eq!(icons.collect(), None);
    done.send((key(1), None)).unwrap();
    let loaded = icons.collect().unwrap();
    assert!(loaded.is_empty());
    assert!(!icons.needs_paint(key(1), &loaded)); // failed, keep placeholder
    assert!(!icons.needs_paint(key(2), &loaded)); // still pending
    assert!(icons.needs_paint(key(3), &loaded)); // skipped while queue full
    assert!(!icons.needs_paint(key(0), &loaded)); // unverifiable identity
    assert!(icons.needs_paint(key(1), &[key(1)]));
    assert!(!icons.needs_paint(key(1), &[key(3)]));
}
#[test]
fn rejects_remote_or_relative_paths() {
    assert!(drive(r"\\host\share\app.exe").is_none());
    assert!(drive(r"c:app.exe").is_none());
    assert!(drive(r"c:\apps\app.exe").is_some());
}
