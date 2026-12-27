//! Hit testing and keyboard navigation on one-second monitor charts.
use std::{collections::VecDeque, time::Instant};

pub(super) fn span<T>(frames: &VecDeque<(Instant, T)>) -> f64 {
    match (frames.front(), frames.back()) {
        (Some((first, _)), Some((last, _))) => last
            .saturating_duration_since(*first)
            .as_secs_f64()
            .clamp(5., 60.),
        _ => 5.,
    }
}

pub(super) fn near<T>(
    frames: &VecDeque<(Instant, T)>,
    fraction: f64,
    valid: impl Fn(&T) -> bool,
) -> Option<Instant> {
    let now = frames.back()?.0;
    let age = (1. - fraction.clamp(0., 1.)) * span(frames);
    frames
        .iter()
        .map(|(at, v)| {
            (
                *at,
                (now.saturating_duration_since(*at).as_secs_f64() - age).abs(),
                v,
            )
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        // A click in a measured gap must not snap across it to a valid neighbour.
        .filter(|(_, diff, v)| *diff < 1.5 && valid(v))
        .map(|p| p.0)
}

pub(super) fn seek<T>(
    frames: &VecDeque<(Instant, T)>,
    marker: Option<Instant>,
    newer: bool,
    valid: impl Fn(&T) -> bool,
) -> Option<Instant> {
    let now = frames.back()?.0;
    let at = marker.unwrap_or(now);
    let mut samples = frames.iter().filter(|(_, v)| valid(v)).map(|f| f.0);
    if newer {
        samples.find(|&t| t > at).filter(|&t| t < now)
    } else {
        samples.rev().find(|&t| t < at).or(marker)
    }
}
