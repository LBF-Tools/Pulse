use super::*;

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
