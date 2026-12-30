use crate::{
    actions,
    collect::{Collector, SystemSample},
    model::{Key, Row, Snapshot},
};
use std::{
    sync::{
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::HWND,
    System::Threading::{
        CallbackMayRunLong, TrySubmitThreadpoolCallback, PTP_CALLBACK_INSTANCE, PTP_SIMPLE_CALLBACK,
    },
    UI::WindowsAndMessaging::{PostMessageW, WM_APP},
};

mod adaptive;
use adaptive::Adaptive;
use adaptive::Reading;

pub const SAMPLE: u32 = WM_APP + 1;
pub const DONE: u32 = WM_APP + 2;
pub const PROBE: u32 = WM_APP + 4;
pub const INITIAL_SESSION: u32 = WM_APP + 10;
// Use the same short interval for the first CPU delta and explicit refreshes.
// Both need two independent samples, even if a scan stalls during startup.
const FAST_SAMPLE: Duration = Duration::from_millis(150);
const MIN_DELTA: Duration = Duration::from_millis(50);

// Keep fixed-rate readings aligned when a Windows timer wakes slightly
// late. Rebase after a stall or overdue F5 instead of issuing catch-up scans.
fn next_scan(
    pace: Pace,
    due: Instant,
    start: Instant,
    end: Instant,
    first: bool,
) -> Option<Instant> {
    let period = pace.period()?;
    if first {
        return Some((start + FAST_SAMPLE).max(end + MIN_DELTA));
    }
    let scheduled = if matches!(pace, Pace::Live | Pace::Eco)
        && start.saturating_duration_since(due) <= Duration::from_millis(50)
    {
        due
    } else {
        start
    };
    let next = scheduled + period;
    Some(if next < end + MIN_DELTA {
        end + period
    } else {
        next
    })
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pace {
    Auto,
    Live,
    Eco,
    Manual,
    Graphs,
}
impl Pace {
    pub fn holds_rows(self) -> bool {
        matches!(self, Self::Manual | Self::Graphs)
    }
    pub fn effective(self, active: bool) -> Self {
        if self == Self::Auto && !active {
            Self::Eco
        } else {
            self
        }
    }
    pub fn period(self) -> Option<Duration> {
        match self {
            Self::Auto | Self::Live => Some(Duration::from_secs(1)),
            Self::Eco => Some(Duration::from_secs(5)),
            Self::Manual | Self::Graphs => None,
        }
    }
}
pub enum Control {
    ReadSession,
    Set(Option<Pace>),
    Io(bool),
    CheckWindows(bool),
    StartIcons(Box<dyn FnOnce() + Send>),
    Interact,
    Refresh,
}
use crate::{
    actions::scheduling::{self, Settings},
    gpu,
};
pub enum Request {
    Adapters(std::sync::Weak<()>),
    Gpu(std::sync::Weak<()>, Arc<gpu::Adapter>, Option<Key>),
    Suspend(Key),
    Threads(std::sync::Weak<Key>),
    Image(std::sync::Weak<Key>, bool),
    Command(std::sync::Weak<Key>),
    Windows(std::sync::Weak<()>),
    Sessions(std::sync::Weak<()>),
    Scheduling(std::sync::Weak<Key>, Option<(Settings, Settings)>),
    Catalog(std::sync::Weak<crate::catalog::Kind>),
    ServiceHost(std::sync::Weak<(String, Key)>),
    ShowStartupItem(String),
    Network(std::sync::Weak<Key>),
    StartupApps,
    Owners(std::sync::Weak<std::path::PathBuf>),
    Memory(u64),
    Traffic(u64),
    StopTraffic,
    // None for the overview, otherwise the cached logical processor count.
    System(u64, Option<u32>),
    Watch(Key, u64),
    WatchGroup(Vec<Key>, u64),
    Path(std::sync::Weak<Key>),
    Lookup(crate::model::FileField, Vec<Key>),
    CopyPath(Key),
    Reveal(Key),
    Launch(actions::launch::Launch, Sender<actions::launch::Outcome>),
    Close(crate::desktops::Target, String),
    End(Key),
    EndTree(actions::tree::Plan),
}
pub enum Reply {
    Adapters(Arc<()>, Vec<gpu::Adapter>),
    Gpu(Arc<()>, Result<gpu::Sample, &'static str>),
    Windows(Arc<()>, Option<Vec<crate::desktops::Window>>),
    WindowClose(&'static str),
    Sessions(Arc<()>, Option<Vec<crate::sessions::Session>>),
    Command(Arc<Key>, Result<String, &'static str>),
    Threads(Arc<Key>, actions::threads::Report),
    Image(Arc<Key>, Result<Box<actions::image::Info>, &'static str>),
    Suspended(Result<actions::suspension::Suspension, &'static str>),
    Scheduling(Arc<Key>, Result<Settings, &'static str>),
    Catalog(Arc<crate::catalog::Kind>, crate::catalog::Inventory),
    ServiceHost(Arc<(String, Key)>, Result<(), &'static str>),
    Network(Arc<Key>, crate::network::Outcome),
    Owners(Arc<std::path::PathBuf>, crate::owners::Outcome),
    Memory(u64, Instant, Option<crate::watch::memory::Sample>),
    Traffic(u64, crate::watch::traffic::Sample),
    System(
        u64,
        Instant,
        SystemSample,
        Option<crate::watch::cpus::Batch>,
    ),
    Watch(Key, u64, Result<crate::watch::Reading, &'static str>),
    WatchGroup(u64, crate::watch::group::Batch),
    Path(Key, Result<String, &'static str>, String),
    Lookup(crate::model::FileField, Vec<(Key, String)>),
    CopyPath(Key, Result<String, &'static str>),
    Action(&'static str),
    EndTree(Result<String, &'static str>),
}
pub struct Sample {
    pub manual: bool,
    pub started: Instant,
    pub snapshot: Option<Snapshot>,
    pub interval: Option<Duration>,
    pub auto_seconds: u64,
    pub between: Vec<GraphPoint>,
}
pub type GraphPoint = (Instant, Option<f64>, Option<f64>);

pub struct Probe {
    pub point: GraphPoint,
    pub free: u64,
}

// Full packets retain every intervening probe. Replace the visible preview
// with that sequence, including any points missed by a busy UI. graph_cpu
// may have merged a probe less than 50 ms before an input-triggered scan.
pub fn merge_probes(history: &mut Vec<GraphPoint>, between: &[GraphPoint], started: Instant) {
    let first = between.first().map_or(started, |p| p.0);
    while history.last().is_some_and(|p| {
        p.0 >= first || started.saturating_duration_since(p.0) < Duration::from_millis(50)
    }) {
        history.pop();
    }
    history.extend_from_slice(between);
}
pub fn memory_percent(ram: Option<(u64, u64)>) -> Option<f64> {
    ram.filter(|&(free, total)| total > 0 && free <= total)
        .map(|(free, total)| 100.0 * (1. - free as f64 / total as f64))
}
// A scan's per-process counters always span the complete scan interval.
// For the graph, use the CPU delta since the latest intermediate probe.
fn graph_cpu(
    now: Instant,
    between: &mut Vec<GraphPoint>,
    scan_cpu: Option<f64>,
    probe_cpu: Option<f64>,
) -> Option<f64> {
    let Some(&(at, load, _)) = between.last() else {
        return scan_cpu;
    };
    let dt = now.saturating_duration_since(at);
    if dt < Duration::from_millis(50) {
        // An input event can request a full scan just after a probe.
        between.pop();
        load
    } else if dt < Duration::from_secs(8) {
        probe_cpu
    } else {
        None
    }
}
impl SystemSample {
    fn activity(self) -> Option<Reading> {
        Some(Reading {
            cpu: self.cpu?,
            available: self.ram?.0,
        })
    }
}
type Slot = Arc<Mutex<Option<Sample>>>;
pub struct Workers {
    pub sample: Slot,
    pub probe: Arc<Mutex<Option<Probe>>>,
    pub spare: Arc<Mutex<Vec<Row>>>,
    pub control: Sender<Control>,
    hwnd: Arc<OnceLock<usize>>,
    actions: Option<ActionWorker>,
}
struct ActionWorker {
    request: Sender<Request>,
    reply: Receiver<Reply>,
}

// Queue the sampler without waiting on the UI thread for thread creation.
// The callback owns the sampler for the session, including idle waits.
fn start_sampler<F: FnOnce() + Send + 'static>(sample: F) {
    // SAFETY: Windows takes the callback context only on success.
    unsafe {
        queue_sampler(sample, |run, task| {
            TrySubmitThreadpoolCallback(run, task, std::ptr::null()) != 0
        });
    }
}

// SAFETY: submit must invoke the callback exactly once with the supplied
// pointer on success and neither retain nor use it on failure.
unsafe fn queue_sampler<F: FnOnce() + Send + 'static>(
    sample: F,
    submit: impl FnOnce(PTP_SIMPLE_CALLBACK, *mut std::ffi::c_void) -> bool,
) {
    unsafe extern "system" fn launch<F: FnOnce() + Send + 'static>(
        instance: PTP_CALLBACK_INSTANCE,
        context: *mut std::ffi::c_void,
    ) {
        // A successful submission transfers this box to exactly one callback.
        let sample = unsafe { Box::from_raw(context.cast::<F>()) };
        checkpoint!("pool_entry");
        // Windows marks this callback as long-running on either return
        // value and retries provisioning capacity itself if necessary.
        unsafe { CallbackMayRunLong(instance) };
        sample();
    }

    let task = Box::into_raw(Box::new(sample));
    checkpoint!("submit_worker");
    if !submit(Some(launch::<F>), task.cast()) {
        // No callback was queued. Fall back to the original direct launch.
        let sample = unsafe { Box::from_raw(task) };
        thread::spawn(*sample);
    }
}

#[test]
fn sampler_runs_once_off_the_caller_even_when_the_pool_rejects_submission() {
    for reject in [false, true] {
        let (send, receive) = mpsc::channel();
        let sample = move || send.send(thread::current().id()).unwrap();
        if reject {
            // SAFETY: reject without retaining or using the context.
            unsafe { queue_sampler(sample, |_, _| false) };
        } else {
            start_sampler(sample);
        }
        let timeout = Duration::from_secs(5);
        assert_ne!(
            receive.recv_timeout(timeout).unwrap(),
            thread::current().id()
        );
        assert_eq!(
            receive.recv_timeout(timeout),
            Err(RecvTimeoutError::Disconnected)
        );
    }
}

impl Workers {
    pub fn start(initial_mode: Option<Pace>) -> Self {
        let hwnd = Arc::new(OnceLock::new());
        let address = hwnd.clone();
        let (control, commands) = mpsc::channel();
        let sample: Slot = Arc::default();
        let write = sample.clone();
        let probe: Arc<Mutex<Option<Probe>>> = Arc::default();
        let preview = probe.clone();
        let spare: Arc<Mutex<Vec<Row>>> = Arc::default();
        let recycle = spare.clone();
        start_sampler(move || {
            checkpoint!("sampler_entry");
            let mut source = Collector::default();
            let mut mode = initial_mode;
            let mut check_windows = false;
            let mut adaptive = Adaptive::new(Instant::now());
            let mut between = Vec::<GraphPoint>::new();
            let mut last = None::<Instant>;
            let mut last_scan = None::<Instant>;
            let mut initial = true;
            // No deadline means the worker sleeps until a command arrives.
            // Unlike a pause, Manual retains counters for consecutive F5 samples.
            let mut due = mode.and_then(Pace::period).map(|_| Instant::now());
            // Keep the graph clock separate. Only an explicit refresh may put
            // a full process scan on the schedule while the list is paused.
            let reset_graph = |mode: Option<Pace>| {
                if mode == Some(Pace::Graphs) {
                    (
                        Some(Instant::now() + Duration::from_secs(1)),
                        SystemSample::read().cpu,
                    )
                } else {
                    (None, None)
                }
            };
            let (mut graph_due, mut graph_base) = reset_graph(mode);
            loop {
                let command = match due.or(graph_due) {
                    None => commands.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(at) => commands.recv_timeout(at.saturating_duration_since(Instant::now())),
                };
                match command {
                    Ok(Control::ReadSession) => {
                        if let Some(&window) = address.get() {
                            if let Some((locked, disconnected)) = crate::sessions::initial_holds() {
                                unsafe {
                                    PostMessageW(
                                        window as HWND,
                                        INITIAL_SESSION,
                                        locked as usize,
                                        disconnected as isize,
                                    );
                                }
                            }
                        }
                        continue;
                    }
                    Ok(Control::Set(next)) => {
                        if next == mode {
                            continue;
                        }
                        let resumed = mode.and_then(Pace::period).is_none();
                        mode = next;
                        (graph_due, graph_base) = reset_graph(mode);
                        adaptive = Adaptive::new(Instant::now());
                        between.clear();
                        preview.lock().unwrap().take();
                        match next.and_then(Pace::period) {
                            None => {
                                due = None;
                                if next.is_none() {
                                    source.reset();
                                    initial = true;
                                    last = None;
                                }
                            }
                            Some(_) if resumed => due = Some(Instant::now()),
                            Some(period) if !initial => due = last.map(|at| at + period),
                            // Preserve the short second reading on a rate change.
                            Some(_) => {}
                        }
                        continue;
                    }
                    Ok(Control::StartIcons(load)) => {
                        // Thread creation can block under load. Keep it off
                        // the UI thread and run extraction independently.
                        let _ = thread::Builder::new().spawn(load);
                        continue;
                    }
                    Ok(Control::CheckWindows(enabled)) => {
                        if enabled && !check_windows && mode.and_then(Pace::period).is_some() {
                            adaptive.wake(Instant::now());
                            due = Some(last.map_or_else(Instant::now, |t| t + FAST_SAMPLE));
                        }
                        check_windows = enabled;
                        continue;
                    }
                    Ok(Control::Io(active)) => {
                        source.enable_io(active);
                        continue;
                    }
                    Ok(Control::Interact) => {
                        if mode == Some(Pace::Auto) {
                            if adaptive.seconds > 1 {
                                due = Some(last.map_or_else(Instant::now, |t| t + FAST_SAMPLE));
                            }
                            adaptive.interact(Instant::now());
                        }
                        continue;
                    }
                    Ok(Control::Refresh) => {
                        if mode.is_some() {
                            adaptive.wake(Instant::now());
                            due = Some(last.map_or_else(Instant::now, |t| t + FAST_SAMPLE));
                        }
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {}
                }
                #[cfg(feature = "startup-trace")]
                crate::startup::delay_scan(last.is_none());
                let start = Instant::now();
                let pace = mode.unwrap();
                let system = SystemSample::read();
                let mut load = None;
                let preview_only = if pace == Pace::Graphs {
                    graph_due = Some(start + Duration::from_secs(1));
                    load = std::mem::replace(&mut graph_base, system.cpu)
                        .zip(system.cpu)
                        .and_then(|(a, b)| crate::model::busy_percent(a, b));
                    // A held list may go hours between F5 samples.
                    between.retain(|p| {
                        start.saturating_duration_since(p.0) <= Duration::from_secs(60)
                    });
                    due.is_none()
                } else if pace == Pace::Auto {
                    let scan = adaptive.sample(start, last, system.activity());
                    load = adaptive.load;
                    !scan
                } else {
                    false
                };
                if preview_only {
                    // A single replaceable preview never advances the process
                    // baseline or makes actions on old rows eligible again.
                    let point = (start, load, memory_percent(system.ram));
                    between.push(point);
                    if let Some((free, _)) = system.ram {
                        let notify = preview
                            .lock()
                            .unwrap()
                            .replace(Probe { point, free })
                            .is_none();
                        if notify {
                            if let Some(&window) = address.get() {
                                unsafe {
                                    PostMessageW(window as HWND, PROBE, 0, 0);
                                }
                            }
                        }
                    }
                    if pace == Pace::Auto {
                        due = Some(start + Duration::from_secs(1));
                    }
                    continue;
                }
                let rows = std::mem::take(&mut *recycle.lock().unwrap());
                checkpoint!("scan");
                let mut snap = source.scan(rows, system);
                checkpoint!("scanned");
                // Use collector timestamps, even if the UI skips a pending packet.
                let interval = snap.as_ref().and_then(|s| {
                    let prev = last_scan.replace(s.at)?;
                    last?;
                    let dt = s.at.saturating_duration_since(prev);
                    (MIN_DELTA..Duration::from_secs(8))
                        .contains(&dt)
                        .then_some(dt)
                });
                if let Some(s) = snap.as_mut() {
                    if pace == Pace::Auto {
                        // Exclude the optional hung-window check and UI work.
                        adaptive.record_scan(s.at.saturating_duration_since(start));
                    }
                    if check_windows {
                        crate::collect::flag_unresponsive(&mut s.rows);
                    }
                    s.cpu = graph_cpu(start, &mut between, s.cpu, load);
                } else {
                    adaptive.wake(start);
                    between.clear();
                }
                checkpoint!("publish_start");
                let mut slot = write.lock().unwrap();
                let notify = slot
                    .replace(Sample {
                        manual: pace.holds_rows(),
                        started: start,
                        snapshot: snap,
                        interval,
                        between: std::mem::take(&mut between),
                        auto_seconds: adaptive.seconds,
                    })
                    .is_none();
                checkpoint!("published");
                drop(slot);
                // Before attach, leave the first sample in the slot. The UI
                // consumes it after attaching, before showing the window.
                if notify {
                    if let Some(&window) = address.get() {
                        unsafe {
                            PostMessageW(window as HWND, SAMPLE, 0, 0);
                        }
                    }
                }
                initial = last.is_none();
                last = Some(start);
                due = next_scan(pace, due.unwrap_or(start), start, Instant::now(), initial);
            }
        });
        Self {
            sample,
            probe,
            spare,
            control,
            hwnd,
            actions: None,
        }
    }
    pub fn attach(&self, hwnd: HWND) {
        self.hwnd
            .set(hwnd as usize)
            .expect("window already attached");
    }
    pub fn request(&mut self, request: Request) {
        let worker = self.actions.get_or_insert_with(|| {
            ActionWorker::start(*self.hwnd.get().expect("window not attached") as HWND)
        });
        let _ = worker.request.send(request);
    }
    pub fn reply(&self) -> Option<Reply> {
        self.actions.as_ref()?.reply.try_recv().ok()
    }
}
impl ActionWorker {
    fn start(hwnd: HWND) -> Self {
        let address = hwnd as usize;
        let (request, work) = mpsc::channel();
        let (send, reply) = mpsc::channel();
        thread::spawn(move || {
            let mut traffic = None;
            let mut inspections = None;
            while let Ok(req) = work.recv() {
                let result = match req {
                    Request::Adapters(id) => {
                        let Some(id) = id.upgrade() else { continue };
                        Reply::Adapters(id, gpu::enumerate())
                    }
                    Request::Launch(job, reply) => {
                        let _ = reply.send(job.start());
                        continue;
                    }
                    Request::Windows(id) => {
                        let Some(id) = id.upgrade() else { continue };
                        Reply::Windows(id, crate::desktops::enumerate())
                    }
                    Request::Sessions(id) => {
                        let Some(id) = id.upgrade() else { continue };
                        Reply::Sessions(id, crate::sessions::enumerate())
                    }
                    Request::Command(id) => {
                        let Some(id) = id.upgrade() else { continue };
                        let result = actions::command::read(*id);
                        Reply::Command(id, result)
                    }
                    Request::Threads(token) => {
                        // WCT calls are synchronous and can stall inside Windows. Keep them
                        // off both the sampler and the worker handling process actions.
                        let inbox = inspections.get_or_insert_with(|| {
                            let (tx, rx) = mpsc::channel::<std::sync::Weak<Key>>();
                            let out = send.clone();
                            thread::spawn(move || {
                                while let Ok(token) = rx.recv() {
                                    if token.strong_count() == 0 {
                                        continue;
                                    }
                                    let result = actions::threads::read(&token);
                                    if let Some(id) = token.upgrade() {
                                        if out.send(Reply::Threads(id, result)).is_err() {
                                            break;
                                        }
                                        unsafe {
                                            PostMessageW(address as HWND, DONE, 0, 0);
                                        }
                                    }
                                }
                            });
                            tx
                        });
                        let _ = inbox.send(token);
                        continue;
                    }
                    Request::Image(id, security) => {
                        let Some(id) = id.upgrade() else { continue };
                        // The other strong reference belongs to this inspector generation.
                        let result =
                            actions::image::inspect(*id, security, || Arc::strong_count(&id) == 1);
                        Reply::Image(id, result)
                    }
                    Request::Suspend(key) => Reply::Suspended(actions::suspension::suspend(key)),
                    Request::Gpu(id, adapter, key) => {
                        let Some(id) = id.upgrade() else { continue };
                        Reply::Gpu(id, adapter.sample(key))
                    }
                    Request::Scheduling(id, change) => {
                        let Some(id) = id.upgrade() else { continue };
                        let result = match change {
                            None => scheduling::read(*id),
                            Some((before, after)) => scheduling::apply(*id, before, after),
                        };
                        Reply::Scheduling(id, result)
                    }
                    Request::Catalog(request) => {
                        let Some(token) = request.upgrade() else {
                            continue;
                        };
                        let inventory = crate::catalog::read(*token);
                        Reply::Catalog(token, inventory)
                    }
                    Request::ServiceHost(request) => {
                        let Some(token) = request.upgrade() else {
                            continue;
                        };
                        let result = crate::catalog::verify_host(&token.0, token.1);
                        Reply::ServiceHost(token, result)
                    }
                    Request::ShowStartupItem(path) => {
                        Reply::Action(actions::reveal_file(&path).unwrap_or_else(|e| e))
                    }
                    Request::StartupApps => {
                        Reply::Action(actions::startup_apps().unwrap_or_else(|e| e))
                    }
                    Request::Network(target) => {
                        let Some(id) = target.upgrade() else {
                            continue;
                        };
                        let result = crate::network::read(*id);
                        Reply::Network(id, result)
                    }
                    Request::Owners(target) => {
                        let Some(path) = target.upgrade() else {
                            continue;
                        };
                        let result = crate::owners::find(&path);
                        Reply::Owners(path, result)
                    }
                    Request::Traffic(token) => {
                        let source = traffic.get_or_insert_with(crate::watch::traffic::Source::new);
                        Reply::Traffic(token, source.read())
                    }
                    Request::StopTraffic => {
                        traffic = None;
                        continue;
                    }
                    Request::Memory(token) => {
                        Reply::Memory(token, Instant::now(), crate::watch::memory::Sample::read())
                    }
                    Request::System(token, grid) => {
                        let at = Instant::now();
                        let sample = SystemSample::read();
                        let cores = grid.and_then(|cached| {
                            crate::watch::cpus::Batch::read(sample.cores, cached)
                        });
                        Reply::System(token, at, sample, cores)
                    }
                    Request::Watch(k, token) => Reply::Watch(k, token, crate::watch::read(k)),
                    Request::WatchGroup(keys, token) => Reply::WatchGroup(
                        token,
                        keys.into_iter()
                            .map(|k| (k, crate::watch::read(k)))
                            .collect(),
                    ),
                    Request::Lookup(field, keys) => {
                        Reply::Lookup(field, actions::image::lookup(field, keys))
                    }
                    Request::Path(selected) => {
                        let Some(k) = selected.upgrade() else {
                            continue;
                        };
                        let path = actions::path(*k);
                        let summary = path
                            .as_deref()
                            .map(actions::image::summary)
                            .unwrap_or_default();
                        Reply::Path(*k, path, summary)
                    }
                    Request::CopyPath(k) => Reply::CopyPath(k, actions::path(k)),
                    Request::Reveal(k) => Reply::Action(actions::reveal(k).unwrap_or_else(|e| e)),
                    Request::Close(window, title) => {
                        Reply::WindowClose(actions::close(window, &title).unwrap_or_else(|e| e))
                    }
                    Request::EndTree(plan) => Reply::EndTree(actions::tree::end(plan)),
                    Request::End(k) => Reply::Action(actions::end(k).unwrap_or_else(|e| e)),
                };
                if send.send(result).is_err() {
                    break;
                }
                unsafe {
                    PostMessageW(address as HWND, DONE, 0, 0);
                }
            }
        });
        Self { request, reply }
    }
}

#[test]
fn preview_merge_fills_missed_points_without_duplicates() {
    let t = Instant::now();
    let point = |s| (t + Duration::from_secs(s), Some(s as f64), Some(33.));
    let batch = [point(1), point(2), point(3), point(4)];
    for mask in 0..16 {
        let mut history = vec![point(0)];
        for (i, &p) in batch.iter().enumerate() {
            if mask & (1 << i) != 0 {
                history.push(p);
            }
        }
        merge_probes(&mut history, &batch, point(5).0);
        assert_eq!(history, (0..5).map(point).collect::<Vec<_>>());
    }
}

#[test]
fn preview_wake_coalesces_only_the_adjacent_probe() {
    let t = Instant::now();
    let first = (t, None, None);
    let probe = (t + Duration::from_secs(1), Some(40.), Some(30.));
    for (ms, count) in [(0, 1), (49, 1), (50, 2), (1000, 2)] {
        let mut history = vec![first, probe];
        merge_probes(&mut history, &[], probe.0 + Duration::from_millis(ms));
        assert_eq!(history.len(), count);
        assert_eq!(history[0], first);
    }
}

#[test]
fn graph_preserves_one_second_spikes_and_merges_immediate_wakes() {
    let t = Instant::now();
    let mut points = vec![];
    assert_eq!(graph_cpu(t, &mut points, Some(12.), None), Some(12.));
    for i in 1..=4 {
        points.push((
            t + Duration::from_secs(i),
            Some(20.),
            memory_percent(Some((3, 4))),
        ));
    }
    assert_eq!(
        graph_cpu(
            t + Duration::from_secs(5),
            &mut points,
            Some(30.),
            Some(70.)
        ),
        Some(70.)
    );
    assert_eq!(points.len(), 4);
    assert_eq!(points[0].2, Some(25.));
    assert_eq!(
        graph_cpu(
            t + Duration::from_millis(4010),
            &mut points,
            Some(22.),
            None
        ),
        Some(20.)
    );
    assert_eq!(points.len(), 3);
    assert_eq!(
        graph_cpu(t + Duration::from_secs(12), &mut points, None, Some(99.)),
        None
    );
}

#[test]
fn manual_worker_takes_one_sample_and_waits_for_another_request() {
    let worker = Workers::start(Some(Pace::Manual));
    let take = || {
        let start = Instant::now();
        loop {
            if let Some(packet) = worker.sample.lock().unwrap().take() {
                return packet;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "sampler did not wake"
            );
            thread::sleep(Duration::from_millis(10));
        }
    };
    worker.control.send(Control::Refresh).unwrap();
    let first = take();
    assert!(first.manual && first.snapshot.is_some() && first.interval.is_none());
    // Neither enabling the window check nor interacting may schedule the
    // normal second reading while the table is held.
    worker.control.send(Control::CheckWindows(true)).unwrap();
    worker.control.send(Control::CheckWindows(false)).unwrap();
    worker.control.send(Control::Interact).unwrap();
    thread::sleep(Duration::from_millis(400));
    assert!(worker.sample.lock().unwrap().is_none());
    worker.control.send(Control::Refresh).unwrap();
    let next = take();
    assert!(next.manual && next.snapshot.is_some() && next.interval.is_some());
    worker.control.send(Control::Set(Some(Pace::Live))).unwrap();
    assert!(!take().manual);
}

#[test]
fn paused_list_keeps_probing_without_scheduled_process_scans() {
    let worker = Workers::start(Some(Pace::Graphs));
    let wait = |probe: bool| {
        let start = Instant::now();
        loop {
            let has_rows = worker.sample.lock().unwrap().is_some();
            if probe {
                assert!(!has_rows, "graph tick refreshed the held table");
                if worker.probe.lock().unwrap().take().is_some() {
                    return;
                }
            } else if has_rows {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "sampler did not wake"
            );
            thread::sleep(Duration::from_millis(10));
        }
    };
    worker.control.send(Control::Interact).unwrap();
    worker.control.send(Control::CheckWindows(true)).unwrap();
    worker.control.send(Control::CheckWindows(false)).unwrap();
    wait(true);
    worker.control.send(Control::Refresh).unwrap();
    wait(false);
    let sample = worker.sample.lock().unwrap().take().unwrap();
    assert!(sample.manual && sample.snapshot.is_some());
    wait(true);
    worker.control.send(Control::Set(Some(Pace::Live))).unwrap();
    wait(false);
    assert!(!worker.sample.lock().unwrap().take().unwrap().manual);
}

#[test]
fn fixed_deadlines_absorb_timer_jitter_for_two_hours() {
    let base = Instant::now();
    for (pace, count) in [(Pace::Live, 7200), (Pace::Eco, 1440)] {
        let mut due = base;
        for i in 0..count {
            let start = due + Duration::from_millis(i % 17);
            let end = start + Duration::from_millis(12);
            due = next_scan(pace, due, start, end, false).unwrap();
        }
        assert_eq!(due, base + Duration::from_secs(7200));
    }
}

#[test]
fn overdue_scans_rebase_without_a_burst() {
    let base = Instant::now();
    let at = |ms| base + Duration::from_millis(ms);
    let next = |pace, start, end, first| next_scan(pace, base, at(start), at(end), first);
    assert_eq!(next(Pace::Live, 0, 20, true), Some(at(150)));
    assert_eq!(next(Pace::Live, 0, 580, true), Some(at(630)));
    assert_eq!(next(Pace::Live, 850, 880, false), Some(at(1850)));
    assert_eq!(next(Pace::Live, 5, 960, false), Some(at(1960)));
    assert_eq!(next(Pace::Eco, 0, 5500, false), Some(at(10500)));
    assert_eq!(next(Pace::Auto, 10, 30, false), Some(at(1010)));
    assert_eq!(next(Pace::Graphs, 10, 30, false), None);
    assert_eq!(next(Pace::Manual, 10, 30, true), None);
}

#[test]
fn refresh_policy() {
    assert_eq!(Pace::Auto.effective(false), Pace::Eco);
    assert_eq!(Pace::Auto.effective(true), Pace::Auto);
    assert_eq!(Pace::Live.effective(false), Pace::Live);
    assert_eq!(Pace::Auto.period(), Some(Duration::from_secs(1)));
    assert_eq!(Pace::Live.period(), Some(Duration::from_secs(1)));
    assert_eq!(Pace::Manual.effective(false), Pace::Manual);
    assert_eq!(Pace::Manual.period(), None);
    assert_eq!(Pace::Graphs.period(), None);
    assert!(Pace::Graphs.effective(false).holds_rows());
    assert_eq!(Pace::Eco.period(), Some(Duration::from_secs(5)));
}
