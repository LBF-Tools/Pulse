use super::*;
use crate::model::spikes::Frame;

pub(super) enum Hit {
    Time(Instant),
    Peak,
    Live,
    Process(Key),
}

fn closest(history: &[GraphPoint], left: i32, right: i32, x: i32) -> Option<Instant> {
    let now = history.last()?.0;
    let span = now
        .saturating_duration_since(history.first()?.0)
        .as_secs_f64()
        .clamp(5., 60.);
    let age =
        span * (right - x).clamp(0, (right - left).max(0)) as f64 / (right - left).max(1) as f64;
    history
        .iter()
        .rev()
        .min_by(|a, b| {
            let distance =
                |p: &GraphPoint| (now.saturating_duration_since(p.0).as_secs_f64() - age).abs();
            distance(a).total_cmp(&distance(b))
        })
        .map(|p| p.0)
}

impl App {
    pub(super) fn spike_index(&self) -> Option<usize> {
        let selected = self.cursor();
        selected
            .and_then(|at| self.history.binary_search_by_key(&at, |p| p.0).ok())
            .or_else(|| self.history.len().checked_sub(1))
    }

    pub(super) fn spike_peak(&self) -> Option<GraphPoint> {
        self.history
            .iter()
            .filter(|p| p.1.is_some())
            .copied()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    pub(super) fn spike_frame(&self) -> Option<&Frame> {
        self.spikes.get(self.history[self.spike_index()?].0)
    }

    pub(super) fn spike_from_header(&self, pt: POINT) -> Option<Hit> {
        if !self.over_metrics(pt) {
            return None;
        }
        let l = self.metric_left() + self.px(144);
        let r = self.metric_left() + self.card_width() - self.px(6);
        if pt.x < l && pt.y >= self.px(32) {
            Some(Hit::Peak)
        } else if (l..=r).contains(&pt.x) {
            Some(closest(&self.history, l, r, pt.x).map_or(Hit::Live, Hit::Time))
        } else {
            None
        }
    }

    pub(super) fn spike_layout(&self) -> (i32, i32) {
        let row = ((self.height - self.px(301)) / 5).clamp(self.px(33), self.px(53));
        (self.height - self.px(44) - row * 5, row)
    }

    pub(super) fn spike_hit(&self, pt: POINT) -> Option<Hit> {
        if !matches!(self.panel.as_ref()?.page, panel::Page::History(_)) {
            return None;
        }
        let p = |v| self.px(v);
        let (rows, step) = self.spike_layout();
        if (p(55)..p(97)).contains(&pt.y) {
            if (self.page_width() - p(100)..self.page_width() - p(16)).contains(&pt.x) {
                return Some(Hit::Live);
            }
            if (self.page_width() - p(250)..self.page_width() - p(104)).contains(&pt.x) {
                return Some(Hit::Peak);
            }
        }
        if (p(18)..self.page_width() - p(18)).contains(&pt.x)
            && (p(102)..rows - p(73)).contains(&pt.y)
        {
            return closest(&self.history, p(38), self.page_width() - p(38), pt.x).map(Hit::Time);
        }
        if (self.page_width() - p(155)..self.page_width() - p(18)).contains(&pt.x)
            && (rows..rows + step * 5).contains(&pt.y)
        {
            let item = self
                .spike_frame()?
                .top
                .get(((pt.y - rows) / step) as usize)?;
            if self.is_live_key(item.key) {
                return Some(Hit::Process(item.key));
            }
        }
        None
    }

    pub(super) unsafe fn show_spikes(&mut self, hit: Hit) {
        if self.show_panel(panel::Page::History(None)) {
            self.spike_action(hit);
        }
    }

    pub(super) unsafe fn spike_action(&mut self, hit: Hit) {
        let at = match hit {
            Hit::Time(t) => Some(t),
            Hit::Live => None,
            Hit::Peak => self.spike_peak().map(|p| p.0),
            Hit::Process(key) => {
                self.show_live_key(key);
                return;
            }
        };
        self.set_cursor(at);
        InvalidateRect(self.h, null(), 0);
    }

    pub(super) unsafe fn spike_key(&mut self, key: u16) -> bool {
        let n = self.spike_index().unwrap_or(0);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_1..=VK_5 => {
                if let Some(entry) = self
                    .spike_frame()
                    .and_then(|f| f.top.get((key - VK_1) as usize))
                {
                    self.spike_action(Hit::Process(entry.key));
                }
            }
            VK_HOME => self.spike_action(Hit::Peak),
            VK_END => self.spike_action(Hit::Live),
            VK_LEFT | VK_RIGHT => {
                let i = if key == VK_LEFT {
                    n.saturating_sub(1)
                } else {
                    n + 1
                };
                self.spike_action(self.history.get(i).map_or(Hit::Live, |p| Hit::Time(p.0)));
            }
            VK_F5 => {
                let _ = self.workers.control.send(Control::Refresh);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_uses_elapsed_time_and_short_graph_padding() {
        let t = Instant::now();
        let pt = |n| (t + Duration::from_secs(n), Some(12.), None);
        let samples = [pt(0), pt(1), pt(2), pt(7)];
        assert_eq!(closest(&samples, 10, 710, 205), Some(pt(2).0));
        assert_eq!(closest(&samples, 10, 710, 708), Some(pt(7).0));
        assert_eq!(closest(&samples[..3], 0, 500, 398), Some(pt(1).0));
        assert_eq!(closest(&[], 0, 500, 400), None);
    }
}
