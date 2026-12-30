use super::*;

// Make ordinary text exactly the highlight colour. Missing highlight text
// then leaves an empty tile. Exercise real GDI drawing without changing the
// user's contrast settings, including a selection change on the same DC.
#[test]
fn highlighted_labels_are_visible_in_both_contrast_polarities() {
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("Pulse contrast fixture"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            980,
            732,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        a.scale(96);
        a.layout();
        let screen = GetDC(h);
        let surface = Surface::new(screen, a.width, a.height).unwrap();
        ReleaseDC(h, screen);
        let dc = surface.dc;
        let mut users = crate::ui::users::Users::default();
        users.rows.push(crate::sessions::Usage::default());
        let mut image = crate::ui::image_info::ImageInfo {
            key: Key { pid: 123, born: 42 }.into(),
            name: "test.exe".into(),
            command: None,
            security: false,
            result: None,
        };
        for (window, label) in [(0, 0xffffff), (0xffffff, 0)] {
            a.theme = Palette::high_contrast(window, label, label, window);
            // Contrast themes use native list drawing. Only the diagnostic
            // may request a completion callback, never item notifications.
            let mut draw = NMLVCUSTOMDRAW::default();
            draw.nmcd.dwDrawStage = CDDS_PREPAINT;
            assert_eq!(a.draw_cell(&mut draw), 0);
            a.view.order.push(0);
            let expected = if cfg!(feature = "startup-trace") {
                CDRF_NOTIFYPOSTPAINT as isize
            } else {
                0
            };
            assert_eq!(a.draw_cell(&mut draw), expected);
            draw.nmcd.dwDrawStage = CDDS_POSTPAINT;
            assert_eq!(a.draw_cell(&mut draw), 0);
            a.view.order.clear();
            let canvas = Canvas {
                a: &a,
                dc,
                compact: false,
            };
            let check = |r: RECT| {
                let center = (r.top + r.bottom) / 2;
                assert_eq!(GetPixel(dc, r.left + 7, center), label);
                let mut ink = 0;
                for y in center - 9..=center + 9 {
                    for x in r.left + 10..r.right - 10 {
                        let pixel = GetPixel(dc, x, y);
                        assert_ne!(pixel, CLR_INVALID);
                        if (pixel & 255).abs_diff(label & 255) > 128 {
                            ink += 1;
                        }
                    }
                }
                assert!(ink > 12, "no legible text on the highlighted surface");
            };
            canvas.users_view(&users);
            check(rect(18, 158, 240, 212));
            for tab in [0, 1] {
                image.security = tab == 1;
                canvas.image_view(&image);
                check(a.image_tab_rect(tab));
                let inactive = a.image_tab_rect(1 - tab);
                assert_eq!(GetPixel(dc, inactive.left + 7, 76), window);
            }
        }
        DestroyWindow(h);
    }
}

#[test]
fn fallback_refresh_clears_the_native_selection_and_actions() {
    use crate::model::Row;
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("Pulse selection test"),
            WS_POPUP | WS_CLIPCHILDREN,
            -30000,
            -30000,
            980,
            732,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        ShowWindow(h, SW_SHOWNOACTIVATE);
        let start = Instant::now();
        let sample = |tick, born| {
            Update::Sample(
                Snapshot {
                    rows: vec![Row {
                        key: Key { pid: 1234, born },
                        name: "fixture.exe".into(),
                        search: "fixture.exe".into(),
                        ..Default::default()
                    }],
                    cpu: None,
                    ram: None,
                    at: start + Duration::from_secs(tick),
                    fallback: true,
                },
                None,
            )
        };
        a.rebuild(sample(0, 0));
        a.select(Some(0));
        a.sync();
        a.rebuild(Update::Sort);
        assert_eq!(a.selected_position(), Some(0));
        assert_ne!(IsWindowVisible(a.c(ACTIONS)), 0);
        a.rebuild(sample(1, 0));
        assert_eq!(a.selected_position(), None);
        assert_eq!(a.selected, None);
        assert_eq!(IsWindowVisible(a.c(ACTIONS)), 0);
        assert!(a.notice.as_ref().unwrap().0.contains("creation time"));
        a.rebuild(sample(2, 1));
        assert_eq!(a.selected_position(), None);
        a.select(Some(0));
        a.sync();
        a.rebuild(sample(3, 1));
        assert_eq!(a.selected_position(), Some(0));
        a.rebuild(sample(4, 2));
        assert_eq!(a.selected_position(), None);
        assert_eq!(IsWindowVisible(a.c(ACTIONS)), 0);
        DestroyWindow(h);
    }
}

#[test]
fn memory_damage_follows_labels_endpoints_and_gaps() {
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("Pulse metric test"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            980,
            732,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        let now = Instant::now();
        a.view.snap = Some(Snapshot {
            rows: Vec::new(),
            cpu: None,
            ram: Some((8 << 30, 16 << 30)),
            at: now,
            fallback: false,
        });
        for dpi in [96, 120, 144, 168, 192] {
            a.scale(dpi);
            a.width = a.px(980);
            a.history = (0..=6)
                .map(|i| (now + Duration::from_secs(i), None, Some(50.)))
                .collect();
            a.preview_free = None;
            let before = a.memory_frame();
            a.history
                .push((now + Duration::from_secs(7), Some(38.), Some(50.01)));
            assert_eq!(a.metric_damage_end(before), a.memory_left());
            let before = a.memory_frame();
            a.preview_free = Some(7 << 30);
            assert_eq!(a.metric_damage_end(before), a.width);
            let before = a.memory_frame();
            a.history.last_mut().unwrap().2 = Some(50.2);
            assert_eq!(a.metric_damage_end(before), a.width);
            let before = a.memory_frame();
            a.history[1].2 = None;
            assert_eq!(a.metric_damage_end(before), a.width);
            a.history[1].2 = Some(62.);
            assert!(a.memory_frame().is_none());
            a.history[1].2 = Some(50.);
            a.history.truncate(2);
            let before = a.memory_frame();
            a.history
                .push((now + Duration::from_secs(2), None, Some(50.)));
            assert_eq!(a.metric_damage_end(before), a.width);
        }
        a.paused = true;
        assert!(a.memory_frame().is_none());
        DestroyWindow(h);
    }
}

// Inspect the exact Win32 update region, including the holes between an
// active row and the totals. A bounding rectangle would miss a full redraw.
#[test]
fn watchlist_damage_tracks_active_rows_resumes_and_exits() {
    use crate::watch::group::Track;
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("Pulse watch test"),
            WS_POPUP | WS_CLIPCHILDREN,
            -30000,
            -30000,
            700,
            652,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        let own = Track::bind(std::process::id());
        let mut sample = crate::watch::read(own.key).unwrap();
        let key = |n| Key { pid: n, born: 1 };
        // No real process lookups. Simulate the incoming samples directly.
        a.session.change(WTS_SESSION_LOCK);
        a.paused = true;
        a.start_watchlist(
            (1..=8)
                .map(|i| Track::new(key(i), "Fixture".into()))
                .collect(),
        );
        a.paused = false;
        a.session.change(WTS_SESSION_UNLOCK);
        // Windows discards invalidation on a hidden parent. Keep this
        // nonactivating tool window offscreen for the region assertions.
        ShowWindow(h, SW_SHOWNOACTIVATE);
        let token = a.watch_token;
        let batch = |s| (1..=8).map(|i| (key(i), Ok(s))).collect();
        for _ in 0..=60 {
            assert!(a.group_reply(token, batch(sample)));
            sample.at += Duration::from_secs(1);
        }
        ValidateRect(h, null());
        assert!(!a.group_reply(token, batch(sample)));
        assert_eq!(GetUpdateRect(h, null_mut(), 0), 0);
        let region = CreateRectRgn(0, 0, 0, 0);
        assert!(!region.is_null());
        for dpi in [96, 120, 144, 168, 192] {
            a.scale(dpi);
            assert_ne!(
                SetWindowPos(
                    h,
                    null_mut(),
                    0,
                    0,
                    a.px(700),
                    a.px(651),
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOMOVE
                ),
                0
            );
            a.layout();
            ValidateRect(h, null());
            sample.at += Duration::from_secs(1);
            sample.ticks += 100000;
            assert!(!a.group_reply(token, vec![(key(3), Ok(sample))]));
            assert_eq!(GetUpdateRgn(h, region, 0), COMPLEXREGION);
            for i in 0..8 {
                let area = a.watch_row(i, 8);
                assert_eq!(
                    RectInRegion(region, &area) != 0,
                    i == 2,
                    "row {i} at {dpi} dpi"
                );
            }
            assert_ne!(PtInRegion(region, a.px(30), a.height - a.px(20)), 0);
        }
        assert!(!a.group_reply(token.wrapping_add(1), vec![(key(1), Err("stale"))]));
        assert!(a.group_reply(token, vec![(key(1), Err("exit"))]));
        assert!(!a.group_reply(token, vec![(key(1), Ok(sample))]));
        a.watch_pause(true);
        a.paused = true;
        a.watch_pause(false);
        a.paused = false;
        assert!(a.group_reply(a.watch_token, batch(sample)));
        DeleteObject(region);
        DestroyWindow(h);
    }
}

// A hidden Win32 parent exercises real native child controls. Only Pulse's
// scale and contrast inputs change, never the desktop or other applications.
#[test]
#[ignore = "Windows control layout across simulated DPI and contrast settings"]
fn scaled_control_layout() {
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("Pulse layout fixture"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            980,
            732,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        for id in [DETAILS, PATH, COPY, LOCATION, ACTIONS, THREADS] {
            assert!(a.ensure_footer_control(id));
        }
        let mut cases = 0;
        for dpi in [96, 120, 144, 168, 192, 96] {
            a.scale(dpi);
            for (dark, contrast) in [(false, false), (true, false), (false, true)] {
                a.theme = Palette::new(dark, contrast);
                a.update_control_style();
                for collapsed in [false, true] {
                    a.nav_collapsed = collapsed;
                    for expanded in [false, true] {
                        a.expanded = expanded;
                        for (width, height) in
                            [(754, 490), (931, 580), (932, 580), (964, 690), (1300, 810)]
                        {
                            assert_ne!(
                                SetWindowPos(
                                    h,
                                    null_mut(),
                                    0,
                                    0,
                                    a.px(width),
                                    a.px(height),
                                    SWP_NOACTIVATE | SWP_NOZORDER
                                ),
                                0
                            );
                            a.layout();
                            let expected = a.control_bounds();
                            let mut placed = Vec::<(usize, RECT)>::new();
                            for (i, &child) in a.controls.iter().enumerate() {
                                let Some((x, y, cx, cy)) = expected[i] else {
                                    continue;
                                };
                                assert!(!child.is_null());
                                let id = GetDlgCtrlID(child) as usize;
                                let mut r = RECT::default();
                                assert_ne!(GetWindowRect(child, &mut r), 0);
                                MapWindowPoints(null_mut(), h, (&mut r as *mut RECT).cast(), 2);
                                assert_eq!(
                                    (r.left, r.top, r.right),
                                    (x, y, x + cx),
                                    "control {id} at {dpi} dpi"
                                );
                                if id != RATE {
                                    assert_eq!(r.bottom, y + cy, "control {id} at {dpi} dpi");
                                }
                                assert!(
                                    r.left >= 0
                                        && r.top >= 0
                                        && r.right <= a.width
                                        && r.bottom <= a.height
                                        && r.left < r.right
                                        && r.top < r.bottom,
                                    "out of bounds {id} at {dpi} dpi"
                                );
                                for (other, s) in &placed {
                                    assert!(s.right<=r.left || r.right<=s.left || s.bottom<=r.top || r.bottom<=s.top,
                                        "controls {other} and {id} overlap at {dpi} dpi, width {width}, contrast {contrast}");
                                }
                                placed.push((id, r));
                            }
                            assert!(placed.len() >= 23);
                            assert_eq!(
                                a.nav_width(),
                                a.px(if collapsed || width < 932 { 56 } else { 174 })
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
        DestroyWindow(h);
        println!("{cases} native control layouts passed across 100 to 200 percent, both sidebar states, details and three palettes");
    }
}

#[test]
fn row_paint_preserves_the_list_drawing_context() {
    use crate::model::Row;
    unsafe {
        let init = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        assert_ne!(InitCommonControlsEx(&init), 0);
        let h = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("Row drawing fixture"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            980,
            732,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut a = App::new(h, Workers::start(None));
        a.theme.contrast = false;
        a.rebuild(Update::Sample(
            Snapshot {
                rows: vec![Row {
                    key: Key { pid: 1234, born: 0 },
                    name: "fixture.exe".into(),
                    cpu: Some(26.5),
                    memory: Some(10 << 20),
                    ..Default::default()
                }],
                cpu: None,
                ram: Some((100 << 20, 500 << 20)),
                at: Instant::now(),
                fallback: true,
            },
            None,
        ));
        let screen = GetDC(h);
        let surface = Surface::new(screen, 980, 80).unwrap();
        ReleaseDC(h, screen);
        let dc = surface.dc;
        let mut d = NMLVCUSTOMDRAW::default();
        d.nmcd.hdc = dc;
        d.nmcd.dwDrawStage = CDDS_ITEMPREPAINT;
        d.nmcd.rc = rect(0, 0, 960, 32);
        for col in 0..6 {
            a.columns[col] = rect(160 * col as i32, 0, 160 * (col as i32 + 1), 32);
        }
        SetBkMode(dc, OPAQUE as i32);
        SetBkColor(dc, 0x112233);
        SetTextColor(dc, 0x445566);
        SetDCBrushColor(dc, 0x778899);
        let state = || {
            let mut r = RECT::default();
            let clip = GetClipBox(dc, &mut r);
            (
                GetCurrentObject(dc, OBJ_FONT as u32),
                GetCurrentObject(dc, OBJ_BRUSH as u32),
                GetCurrentObject(dc, OBJ_PEN as u32),
                GetBkMode(dc),
                GetBkColor(dc),
                GetTextColor(dc),
                GetDCBrushColor(dc),
                GetDCPenColor(dc),
                GetTextAlign(dc),
                (clip, r.left, r.top, r.right, r.bottom),
            )
        };
        for (left, row) in [(0, 0), (320, 0), (320, 1)] {
            IntersectClipRect(dc, left, 0, 960, 32);
            d.nmcd.dwItemSpec = row;
            let before = state();
            assert_eq!(
                a.draw_cell(&mut d),
                if row == 0 {
                    CDRF_SKIPDEFAULT as isize
                } else {
                    0
                }
            );
            assert_eq!(state(), before);
        }
        DestroyWindow(h);
    }
}

#[test]
fn clipping_keeps_partial_cells_and_the_unoccupied_row_margin() {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        assert!(!dc.is_null());
        let bitmap = CreateBitmap(180, 90, 1, 1, null());
        assert!(!bitmap.is_null());
        let old = SelectObject(dc, bitmap);
        let mut columns = [RECT::default(); columns::COUNT];
        // PID was dragged past CPU. The name is partially scrolled offscreen.
        columns[0] = rect(-10, 0, 40, 20);
        columns[1] = rect(80, 0, 120, 20);
        columns[2] = rect(40, 0, 80, 20);
        let layout = Columns::from_mask(0b111);
        let cells = |top| visible_cells(dc, rect(0, top, 180, top + 20), &columns, layout);
        assert_eq!(cells(20), Some(0b111));
        IntersectClipRect(dc, 39, 20, 121, 40);
        assert_eq!(cells(0), None);
        assert_eq!(cells(20), Some(0b111));
        assert_eq!(cells(40), None);
        ExcludeClipRect(dc, 40, 20, 80, 40);
        assert_eq!(cells(20), Some(0b011));
        IntersectClipRect(dc, 120, 20, 121, 40);
        assert_eq!(cells(20), Some(0));
        IntersectClipRect(dc, 0, 0, 120, 40);
        assert_eq!(cells(20), None);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
}

// Compare the optimized path with the former renderer on the same in-memory
// 32-bit surface. Both calls use Windows' installed fonts and smoothing.
#[test]
fn label_pixels_match_draw_text_at_multiple_scales() {
    unsafe {
        const W: i32 = 400;
        const H: i32 = 80;
        let dc = CreateCompatibleDC(null_mut());
        assert!(!dc.is_null());
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: W,
                biHeight: -H,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        assert!(!bitmap.is_null() && !bits.is_null());
        let old = SelectObject(dc, bitmap);
        SetBkMode(dc, TRANSPARENT as i32);
        let pixels = || {
            GdiFlush();
            std::slice::from_raw_parts(bits.cast::<u32>(), (W * H) as usize).to_vec()
        };
        let mut mismatch = vec![];
        for dpi in [96, 120, 144, 192] {
            let p = |n: i32| (n * dpi + 48) / 96;
            for (height, weight) in [(14, 400), (13, 600), (24, 600)] {
                let font = CreateFontW(
                    -p(height),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    w!("Segoe UI"),
                );
                assert!(!font.is_null());
                let prior = SelectObject(dc, font);
                for (s, width) in [
                    ("12.5%", 84),
                    ("0.0%", 84),
                    ("100.0%", 90),
                    ("99.9%", 90),
                    ("412.7 MiB", 134),
                    ("100388", 78),
                    ("4294967295", 115),
                    ("0.0%", 19),
                    ("1200.8 MiB", 48),
                    ("—", 78),
                ] {
                    let mut r = rect(3, 2, 3 + p(width), 2 + p(29));
                    fill(dc, rect(0, 0, W, H), 0x001a1814);
                    SetTextColor(dc, 0x00e4e0dc);
                    DrawTextW(
                        dc,
                        wide(s).as_ptr(),
                        -1,
                        &mut r,
                        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | DT_RIGHT,
                    );
                    let expected = pixels();
                    // Seed the surface with a different color so a missing
                    // background fill cannot pass on the reference pixels.
                    fill(dc, rect(0, 0, W, H), 0x00382011);
                    row_fill(dc, rect(0, 0, W, H), 0x001a1814);
                    number(dc, s, r, font, 0x00e4e0dc);
                    if pixels() != expected {
                        mismatch.push((dpi, height, s));
                    }
                }
                SelectObject(dc, prior);
                DeleteObject(font);
            }
        }
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        assert!(mismatch.is_empty(), "pixel mismatches {mismatch:?}");
    }
}
