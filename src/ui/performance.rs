use super::*;
use crate::{
    actions::scheduling::{Settings, LEVELS},
    gpu,
};
use std::{collections::VecDeque, sync::Arc};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_current_request_updates_gpu_and_history_is_bounded() {
        let id = Arc::new(());
        let mut g = Gpu {
            pending: Some(id.clone()),
            ..Default::default()
        };
        assert!(!g.accept(Arc::new(())));
        assert!(g.accept(id.clone()));
        assert!(!g.accept(id));
        let now = Instant::now();
        for i in 0..100 {
            g.receive(gpu::Sample {
                at: now + Duration::from_secs(i),
                ticks: vec![Some(i * 3_000_000), Some(i * 6_000_000), None],
                bytes: None,
            });
        }
        assert_eq!(g.history.len(), 61);
        assert_eq!(g.history.back().unwrap().1, Some(60.));
        g.last = None;
        g.receive(gpu::Sample {
            at: now + Duration::from_secs(103),
            ticks: vec![Some(0)],
            bytes: None,
        });
        assert_eq!(g.history.back().unwrap().1, None);
    }
    #[test]
    fn editing_cancels_review_and_rejects_empty_selection() {
        let initial = Settings {
            power: None,
            priority: LEVELS[2].0,
            mask: 1,
            allowed: 5,
        };
        let mut s = Scheduling {
            key: Key { pid: 10, born: 1 },
            name: String::new(),
            cursor: 0,
            review: true,
            status: "",
            settings: Some((initial, initial)),
            pending: None,
        };
        s.edit(VK_SPACE);
        assert!(!s.dirty() && !s.review);
        s.edit(VK_RIGHT);
        s.edit(VK_SPACE);
        assert!(!s.dirty());
        s.edit(VK_RIGHT);
        s.edit(VK_SPACE);
        assert!(s.dirty());
        assert_eq!(s.settings.unwrap().1.mask, 4);
    }
}

#[derive(Default)]
pub(super) struct Gpu {
    pub target: Option<(Key, String)>,
    pub error: Option<&'static str>,
    pub adapters: Vec<Arc<gpu::Adapter>>,
    pub index: usize,
    pub page: usize,
    pub hold: bool,
    pub pending: Option<Arc<()>>,
    pub last: Option<gpu::Sample>,
    pub rates: Vec<Option<f64>>,
    pub history: VecDeque<(Instant, Option<f64>)>,
}
impl Gpu {
    pub fn current(&self) -> Option<&gpu::Adapter> {
        self.adapters.get(self.index).map(Arc::as_ref)
    }
    fn clear(&mut self) {
        self.error = None;
        self.last = None;
        self.pending = None;
        self.rates.clear();
        self.history.clear();
    }
    fn accept(&mut self, id: Arc<()>) -> bool {
        if self.pending.as_ref().is_some_and(|p| Arc::ptr_eq(p, &id)) {
            self.pending = None;
            true
        } else {
            false
        }
    }
    fn receive(&mut self, s: gpu::Sample) {
        self.rates.clear();
        if let Some(old) = &self.last {
            let elapsed = s.at.saturating_duration_since(old.at);
            self.rates.extend(
                old.ticks
                    .iter()
                    .zip(&s.ticks)
                    .map(|(&a, &b)| gpu::load(a, b, elapsed)),
            );
        }
        let peak = self.rates.iter().flatten().copied().reduce(f64::max);
        self.history.push_back((s.at, peak));
        while self.history.len() > 64
            || self
                .history
                .front()
                .is_some_and(|p| s.at.duration_since(p.0) > Duration::from_secs(60))
        {
            self.history.pop_front();
        }
        self.last = Some(s);
    }
}

pub(super) struct Scheduling {
    pub key: Key,
    pub name: String,
    pub settings: Option<(Settings, Settings)>,
    pub cursor: usize,
    pub review: bool,
    pub status: &'static str,
    pending: Option<Arc<Key>>,
}
impl Scheduling {
    pub fn dirty(&self) -> bool {
        self.settings.is_some_and(|(a, b)| a != b && b.valid())
    }
    fn edit(&mut self, key: u16) -> bool {
        let Some((old, s)) = &mut self.settings else {
            return false;
        };
        let count = (usize::BITS - s.allowed.leading_zeros()) as usize;
        match key {
            VK_1..=VK_5 => s.choose_priority(LEVELS[(key - VK_1) as usize].0, *old),
            VK_E if s.power.is_some() => s.toggle_efficiency(*old),
            VK_A => s.mask = s.allowed,
            VK_DELETE => s.mask = 0,
            VK_LEFT => self.cursor = self.cursor.saturating_sub(1),
            VK_RIGHT => self.cursor = (self.cursor + 1).min(count.saturating_sub(1)),
            VK_UP => self.cursor = self.cursor.saturating_sub(16),
            VK_DOWN if self.cursor + 16 < count => self.cursor += 16,
            VK_SPACE => s.mask ^= s.allowed & (1usize << self.cursor),
            _ => return false,
        }
        self.review = false;
        self.status = "";
        true
    }
}
impl App {
    pub(super) fn gpu(&self) -> Option<&Gpu> {
        match &self.panel.as_ref()?.page {
            panel::Page::Gpu(g) => Some(g),
            _ => None,
        }
    }
    fn gpu_mut(&mut self) -> Option<&mut Gpu> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Gpu(g) => Some(g),
            _ => None,
        }
    }
    pub(super) fn scheduling(&self) -> Option<&Scheduling> {
        match &self.panel.as_ref()?.page {
            panel::Page::Scheduling(s) => Some(s),
            _ => None,
        }
    }
    fn scheduling_mut(&mut self) -> Option<&mut Scheduling> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Scheduling(s) => Some(s),
            _ => None,
        }
    }
    pub(super) unsafe fn show_gpu(&mut self, process: bool) {
        let target = if process {
            if self.stale() {
                return;
            }
            let Some(row) = self
                .selected_position()
                .and_then(|i| self.view.row(i))
                .filter(|r| r.key.born != 0)
            else {
                return;
            };
            Some((row.key, row.name.clone()))
        } else {
            None
        };
        if self.show_panel(panel::Page::Gpu(Box::new(Gpu {
            target,
            ..Default::default()
        }))) {
            self.schedule();
            self.rescan_gpu();
        }
    }
    fn rescan_gpu(&mut self) {
        if self.paused {
            return;
        }
        let Some(g) = self.gpu_mut() else { return };
        let id = Arc::new(());
        *g = Gpu {
            target: g.target.take(),
            pending: Some(id.clone()),
            ..Default::default()
        };
        self.workers.request(Request::Adapters(Arc::downgrade(&id)));
    }
    pub(super) fn gpu_adapters(&mut self, id: Arc<()>, list: Vec<gpu::Adapter>) {
        let Some(g) = self.gpu_mut() else {
            return;
        };
        if !g.accept(id) {
            return;
        }
        g.adapters = list.into_iter().map(Arc::new).collect();
        self.poll_gpu();
    }
    pub(super) fn poll_gpu(&mut self) {
        if self.paused {
            return;
        }
        let Some(g) = self.gpu_mut() else { return };
        if g.hold
            || g.error.is_some()
            || g.pending.is_some()
            || g.last
                .as_ref()
                .is_some_and(|s| s.at.elapsed() < Duration::from_millis(750))
        {
            return;
        }
        let Some(adapter) = g.adapters.get(g.index).cloned() else {
            return;
        };
        let id = Arc::new(());
        g.pending = Some(id.clone());
        let key = g.target.as_ref().map(|t| t.0);
        self.workers
            .request(Request::Gpu(Arc::downgrade(&id), adapter, key));
    }
    pub(super) fn gpu_pause(&mut self, pause: bool) {
        let Some(g) = self.gpu_mut() else {
            return;
        };
        if pause {
            g.pending = None;
        } else if !g.hold {
            if g.current().is_none() {
                self.rescan_gpu();
            } else {
                g.last = None;
                self.poll_gpu();
            }
        }
    }
    pub(super) fn gpu_reply(&mut self, id: Arc<()>, s: Result<gpu::Sample, &'static str>) {
        if let Some(g) = self.gpu_mut() {
            if g.accept(id) {
                match s {
                    Ok(sample) => g.receive(sample),
                    Err(err) => {
                        g.clear();
                        g.error = Some(err);
                    }
                }
            }
        }
    }
    pub(super) unsafe fn show_scheduling(&mut self) {
        if !self.live_table() || self.stale() {
            return;
        }
        let Some(r) = self
            .selected_position()
            .and_then(|pos| self.view.row(pos))
            .filter(|r| r.actionable())
        else {
            return;
        };
        let s = Scheduling {
            key: r.key,
            name: r.name.clone(),
            settings: None,
            pending: None,
            cursor: 0,
            review: false,
            status: "",
        };
        if self.show_panel(panel::Page::Scheduling(Box::new(s))) {
            self.schedule();
            self.request_settings(false);
        }
    }
    fn request_settings(&mut self, apply: bool) {
        if self.paused {
            return;
        }
        let Some(s) = self.scheduling_mut() else {
            return;
        };
        if s.pending.is_some() || (apply && !(s.review && s.dirty())) {
            return;
        }
        let id = Arc::new(s.key);
        let change = if apply { s.settings } else { None };
        s.pending = Some(id.clone());
        s.settings = None;
        s.review = false;
        s.status = if apply {
            "Applying changes…"
        } else {
            "Reading current settings…"
        };
        self.workers
            .request(Request::Scheduling(Arc::downgrade(&id), change));
    }
    pub(super) fn scheduling_reply(
        &mut self,
        id: Arc<Key>,
        result: Result<Settings, &'static str>,
    ) {
        let Some(s) = self.scheduling_mut() else {
            return;
        };
        if !s.pending.as_ref().is_some_and(|p| Arc::ptr_eq(p, &id)) {
            return;
        }
        s.pending = None;
        match result {
            Ok(settings) => {
                s.cursor = settings.mask.trailing_zeros().min(usize::BITS - 1) as usize;
                s.settings = Some((settings, settings));
                s.status = "Verified";
            }
            Err(msg) => s.status = msg,
        }
    }
    pub(super) fn gpu_split(&self) -> i32 {
        (self.height * 2 / 5).clamp(self.px(254), self.px(420))
    }
    pub(super) fn gpu_page_size(&self) -> usize {
        ((self.height - self.gpu_split() - self.px(90)) / self.px(36)).max(1) as usize * 2
    }
    pub(super) unsafe fn performance_key(&mut self, key: u16, ctrl: bool) -> bool {
        let size = self.gpu_page_size();
        if key == VK_ESCAPE {
            self.close_panel();
        } else if let Some(g) = self.gpu_mut() {
            match key {
                VK_F5 => self.rescan_gpu(),
                VK_SPACE if g.current().is_none() || g.error.is_some() => return true,
                VK_SPACE => {
                    g.hold = !g.hold;
                    let hold = g.hold;
                    self.gpu_pause(hold);
                }
                VK_LEFT | VK_RIGHT if g.adapters.len() > 1 => {
                    let n = g.adapters.len();
                    g.index = (g.index + if key == VK_LEFT { n - 1 } else { 1 }) % n;
                    g.clear();
                    g.page = 0;
                    g.hold = false;
                    self.poll_gpu();
                }
                VK_PRIOR | VK_NEXT => {
                    let last = g.current().map_or(0, |a| (a.engines.len() - 1) / size);
                    let page = g.page.min(last);
                    g.page = if key == VK_PRIOR {
                        page.saturating_sub(1)
                    } else {
                        (page + 1).min(last)
                    };
                }
                _ => return false,
            }
        } else if let Some(s) = self.scheduling_mut() {
            match key {
                VK_F5 => self.request_settings(false),
                VK_RETURN if ctrl && !s.dirty() => return true,
                VK_RETURN if ctrl => {
                    if s.review {
                        self.request_settings(true);
                    } else {
                        s.review = true;
                    }
                }
                _ => {
                    if !s.edit(key) {
                        return false;
                    }
                }
            }
        } else {
            return false;
        }
        InvalidateRect(self.h, null(), 0);
        true
    }

    pub(super) unsafe fn performance_click(&mut self, pt: POINT) {
        let (w, h) = (self.page_width(), self.height);
        let p = |v| self.px(v);
        let (x, y) = (pt.x, pt.y);
        let key = if let Some(g) = self.gpu() {
            if (p(56)..p(93)).contains(&y) && (w - p(117)..w - p(18)).contains(&x) {
                VK_SPACE
            } else if g.adapters.len() > 1
                && (p(56)..p(93)).contains(&y)
                && (w - p(220)..w - p(122)).contains(&x)
            {
                if x < w - p(171) {
                    VK_LEFT
                } else {
                    VK_RIGHT
                }
            } else if (self.gpu_split() + p(4)..self.gpu_split() + p(44)).contains(&y)
                && (w - p(120)..w - p(18)).contains(&x)
            {
                if x < w - p(69) {
                    VK_PRIOR
                } else {
                    VK_NEXT
                }
            } else {
                return;
            }
        } else if let Some(s) = self.scheduling() {
            if (p(55)..p(96)).contains(&y) && (w - p(141)..w - p(18)).contains(&x) {
                VK_F5
            } else if (p(55)..p(96)).contains(&y)
                && (w - p(346)..w - p(144)).contains(&x)
                && s.settings.is_some_and(|(_, v)| v.power.is_some())
            {
                VK_E
            } else if (h - p(63)..h - p(19)).contains(&y) && s.dirty() {
                let right = if s.review { w - p(156) } else { w - p(18) };
                if (right - p(133)..right).contains(&x) {
                    VK_RETURN
                } else if s.review && (w - p(151)..w - p(18)).contains(&x) {
                    self.scheduling_mut().unwrap().review = false;
                    InvalidateRect(self.h, null(), 0);
                    return;
                } else {
                    return;
                }
            } else if !(p(18)..w - p(18)).contains(&x) {
                return;
            } else if (p(131)..p(173)).contains(&y) {
                VK_1 + ((x - p(18)) * 5 / (w - p(36))) as u16
            } else if (p(181)..p(220)).contains(&y) && x >= w - p(155) {
                if x < w - p(87) {
                    VK_A
                } else {
                    VK_DELETE
                }
            } else if (p(223)..p(223) + 4 * p(36)).contains(&y) {
                let i = ((y - p(223)) / p(36) * 16 + (x - p(18)) * 16 / (w - p(36))) as usize;
                if !s
                    .settings
                    .is_some_and(|(_, s)| s.allowed & (1usize << i) != 0)
                {
                    return;
                }
                self.scheduling_mut().unwrap().cursor = i;
                VK_SPACE
            } else {
                return;
            }
        } else {
            return;
        };
        self.performance_key(key, key == VK_RETURN);
    }
}
