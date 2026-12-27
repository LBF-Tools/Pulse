use super::*;

// Keep each contiguous segment independent, but submit the entire grid in
// one GDI call per layer. In particular a missing reading must break both
// the line and its fill, even when it falls in the middle of a tile.
#[derive(Default)]
pub(super) struct Traces {
    total: Vec<POINT>,
    kernel: Vec<POINT>,
    lengths: Vec<u32>,
    areas: Vec<POINT>,
    polygons: Vec<i32>,
    ends: Vec<(POINT, Option<POINT>)>,
    start: usize,
}

impl Traces {
    pub(super) fn new(count: usize, frames: usize, kernel: bool, shade: bool) -> Self {
        Self {
            total: Vec::with_capacity(count * frames),
            kernel: Vec::with_capacity(if kernel { count * frames } else { 0 }),
            areas: Vec::with_capacity(if shade { count * (frames + 2) } else { 0 }),
            lengths: Vec::with_capacity(count),
            polygons: Vec::with_capacity(count),
            ends: Vec::with_capacity(count),
            ..Self::default()
        }
    }
    pub(super) fn point(&mut self, x: i32, y: i32, kernel: Option<i32>) {
        self.total.push(POINT { x, y });
        if let Some(y) = kernel {
            self.kernel.push(POINT { x, y });
        }
    }
    pub(super) fn finish(&mut self, base: i32, shade: bool) {
        let n = self.total.len() - self.start;
        if n == 0 {
            return;
        }
        let last = *self.total.last().unwrap();
        self.ends.push((last, self.kernel.last().copied()));
        if n == 1 {
            self.total.pop();
            self.kernel.pop();
            return;
        }
        self.lengths.push(n as u32);
        if shade {
            let segment = &self.total[self.start..];
            self.areas.extend_from_slice(segment);
            self.areas.push(POINT { x: last.x, y: base });
            self.areas.push(POINT {
                x: segment[0].x,
                y: base,
            });
            self.polygons.push((n + 2) as i32);
        }
        self.start = self.total.len();
    }
    pub(super) unsafe fn draw(&self, dc: HDC, t: theme::Palette) {
        if !self.polygons.is_empty() {
            SelectObject(dc, GetStockObject(NULL_PEN));
            SelectObject(dc, GetStockObject(DC_BRUSH));
            SetDCBrushColor(dc, mix(t.panel, t.teal, 22));
            PolyPolygon(
                dc,
                self.areas.as_ptr(),
                self.polygons.as_ptr(),
                self.polygons.len() as i32,
            );
        }
        SelectObject(dc, GetStockObject(DC_PEN));
        for (points, color, overlay) in
            [(&self.total, t.teal, false), (&self.kernel, t.amber, true)]
        {
            // PolyPolyline consumes the sum of lengths from both buffers.
            if !points.is_empty() && points.len() == self.total.len() {
                SetDCPenColor(dc, color);
                PolyPolyline(
                    dc,
                    points.as_ptr(),
                    self.lengths.as_ptr(),
                    self.lengths.len() as u32,
                );
            }
            for &(busy, active) in &self.ends {
                let end = if overlay {
                    let Some(v) = active else { continue };
                    v
                } else {
                    busy
                };
                row_fill(dc, rect(end.x - 1, end.y - 1, end.x + 1, end.y + 1), color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_points_and_gaps_are_never_connected() {
        let mut lines = Traces::default();
        for n in [0, 1, 3, 1, 0, 2] {
            for x in 0..n {
                lines.point(x, 4, Some(7));
            }
            lines.finish(9, true);
        }
        assert_eq!(lines.lengths, [3, 2]);
        assert_eq!(lines.polygons, [5, 4]);
        assert_eq!(lines.total.len(), 5);
        assert_eq!(lines.kernel.len(), 5);
        assert_eq!(lines.areas.len(), 9);
        assert_eq!(lines.ends.len(), 4);
        assert_eq!((lines.areas[3].x, lines.areas[3].y), (2, 9));
        assert_eq!((lines.areas[4].x, lines.areas[4].y), (0, 9));
    }
    #[test]
    fn unshaded_total_only_needs_one_trace() {
        let mut lines = Traces::new(1, 2, false, false);
        lines.point(0, 3, None);
        lines.point(1, 4, None);
        lines.finish(5, false);
        assert!(lines.kernel.is_empty() && lines.areas.is_empty());
        assert_eq!(lines.lengths, [2]);
        assert!(lines.ends[0].1.is_none());
    }
}
