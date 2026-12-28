//! Optional notification-area meter. The table sampler stays asleep.
use super::*;
use crate::{collect::SystemSample, model::busy_percent};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconGetRect, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP,
    NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETFOCUS, NIM_SETVERSION, NINF_KEY, NIN_SELECT,
    NOTIFYICONDATAW, NOTIFYICONIDENTIFIER, NOTIFYICON_VERSION_4,
};

pub(super) const EVENT: u32 = WM_APP + 7;
pub(super) const HIDE: u32 = WM_APP + 8;
pub(super) const FALLBACK: u32 = WM_APP + 9;
pub(super) const TIMER: usize = 2;
const ID: u32 = 1;
const SIZE: i32 = 32;
const INTERVAL: u32 = 2000;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Bars([Option<u8>; 2]);

impl Bars {
    fn new(cpu: Option<f64>, memory: Option<f64>) -> Self {
        Self([cpu, memory].map(|v| v.map(|p| (p.clamp(0., 100.) * 0.24).round() as u8)))
    }

    fn pixel(self, x: i32, y: i32) -> u32 {
        // Opaque ARGB inside a rounded tile, transparent outside it.
        let dx = (5 - x).max(x - 26).max(0);
        let dy = (5 - y).max(y - 26).max(0);
        if dx * dx + dy * dy > 29 {
            return 0;
        }
        let i = match x {
            4..=13 => 0,
            18..=27 => 1,
            _ => return 0xff10212d,
        };
        if !(4..28).contains(&y) {
            return 0xff10212d;
        }
        match self.0[i] {
            None if (15..=16).contains(&y) => 0xffe6edf3,
            Some(n) if 28 - y <= i32::from(n) => [0xff58e4c3, 0xff79adff][i],
            _ => 0xff344a5d,
        }
    }

    unsafe fn icon(self) -> HICON {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let color = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() {
            return null_mut();
        }
        let mask = CreateBitmap(SIZE, SIZE, 1, 1, [0u32; SIZE as usize].as_ptr().cast());
        let mut icon = null_mut();
        if !mask.is_null() && !bits.is_null() {
            for y in 0..SIZE {
                for x in 0..SIZE {
                    bits.cast::<u32>()
                        .add((y * SIZE + x) as usize)
                        .write(self.pixel(x, y));
                }
            }
            icon = CreateIconIndirect(&ICONINFO {
                fIcon: 1,
                hbmMask: mask,
                hbmColor: color,
                ..Default::default()
            });
        }
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}

fn data(h: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: ID,
        ..Default::default()
    }
}

pub(super) struct Meter {
    window: HWND,
    cpu: Option<(u64, u64)>,
    bars: Option<Bars>,
    icon: HICON,
    added: bool,
}

impl Drop for Meter {
    fn drop(&mut self) {
        unsafe {
            KillTimer(self.window, TIMER);
            if self.added {
                Shell_NotifyIconW(NIM_DELETE, &data(self.window));
            }
            if !self.icon.is_null() {
                DestroyIcon(self.icon);
            }
        }
    }
}

impl Meter {
    unsafe fn start(window: HWND) -> Option<Self> {
        let mut meter = Self {
            window,
            cpu: None,
            bars: None,
            icon: null_mut(),
            added: false,
        };
        (SetTimer(window, TIMER, INTERVAL, None) != 0 && meter.update(false)).then_some(meter)
    }

    unsafe fn update(&mut self, locked: bool) -> bool {
        let (bars, tip) = if locked {
            self.cpu = None;
            (Bars::new(None, None), "Pulse · Monitoring paused".into())
        } else {
            let current = SystemSample::read();
            let cpu = std::mem::replace(&mut self.cpu, current.cpu)
                .zip(current.cpu)
                .and_then(|(a, b)| busy_percent(a, b));
            let memory = memory_percent(current.ram);
            let label = |v: Option<f64>| v.map_or_else(|| "—".into(), |n| format!("{n:.1}%"));
            (
                Bars::new(cpu, memory),
                format!(
                    "Pulse · CPU {}  ·  Memory {}\nClick to restore",
                    label(cpu),
                    label(memory)
                ),
            )
        };
        let mut d = data(self.window);
        d.uFlags = NIF_TIP | NIF_SHOWTIP;
        for (dst, src) in d.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dst = src;
        }
        if self.bars != Some(bars) {
            let icon = bars.icon();
            if icon.is_null() {
                return false;
            }
            if !self.icon.is_null() {
                DestroyIcon(self.icon);
            }
            self.icon = icon;
            self.bars = Some(bars);
            d.uFlags |= NIF_ICON;
            d.hIcon = icon;
        }
        if self.added && Shell_NotifyIconW(NIM_MODIFY, &d) != 0 {
            return true;
        }
        // Explorer can restart while the window is hidden. Re-register on the
        // next reading, or return the minimized window to the taskbar.
        d.uFlags |= NIF_ICON | NIF_MESSAGE;
        d.hIcon = self.icon;
        d.uCallbackMessage = EVENT;
        if Shell_NotifyIconW(NIM_ADD, &d) == 0 {
            return false;
        }
        self.added = true;
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &d) != 0
    }
}

impl App {
    pub(super) unsafe fn tray_tick(&mut self, session_change: bool) {
        let Some(meter) = &mut self.tray else { return };
        if self.session.held() && !session_change {
            return;
        }
        let timer_ok = if !session_change {
            true
        } else if self.session.held() {
            KillTimer(self.h, TIMER);
            true
        } else {
            SetTimer(self.h, TIMER, INTERVAL, None) != 0
        };
        if !timer_ok || !meter.update(self.session.held()) {
            self.tray = None;
            PostMessageW(self.h, FALLBACK, 0, 0);
        }
    }
}

// ShowWindow and popup menus may send nested focus, layout and paint messages.
// Call them only after releasing the App borrow.
pub(super) unsafe fn handle(h: HWND, msg: u32, l: isize) {
    if msg == HIDE {
        let hide = APP.with(|slot| {
            let mut state = slot.try_borrow_mut().ok()?;
            let a = state.as_mut()?;
            if !a.tray_enabled || a.session.held() || a.tray.is_some() || IsIconic(h) == 0 {
                return None;
            }
            a.tray = Some(Meter::start(h)?);
            Some(())
        });
        if hide.is_some() {
            ShowWindow(h, SW_HIDE);
        }
        return;
    }
    let active = APP.with(|slot| {
        slot.try_borrow()
            .is_ok_and(|s| s.as_ref().is_some_and(|a| a.tray.is_some()))
    });
    if msg == FALLBACK {
        if !active && IsIconic(h) != 0 && IsWindowVisible(h) == 0 {
            ShowWindow(h, SW_SHOWMINNOACTIVE);
        }
        return;
    }
    if !active || (l as u32 >> 16) != ID {
        return;
    }
    let event = l as u32 & 0xffff;
    if event == WM_CONTEXTMENU {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, 1, w!("&Restore Pulse"));
        SetMenuDefaultItem(menu, 1, 0);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, 2, w!("E&xit Pulse"));
        // A keyboard invocation may be far from the pointer. Anchor the
        // popup to the shell's icon rectangle when it is on screen.
        let id = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: h,
            uID: ID,
            ..Default::default()
        };
        let mut bounds = RECT::default();
        let mut at = POINT::default();
        if Shell_NotifyIconGetRect(&id, &mut bounds) == 0 && bounds.right > bounds.left {
            at.x = (bounds.left + bounds.right) / 2;
            at.y = bounds.top;
        } else {
            GetCursorPos(&mut at);
        }
        SetForegroundWindow(h);
        let command = menu::track(h, menu, at, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN);
        DestroyMenu(menu);
        PostMessageW(h, WM_NULL, 0, 0);
        match command {
            1 => {}
            2 => {
                PostMessageW(h, WM_CLOSE, 0, 0);
                return;
            }
            _ => {
                Shell_NotifyIconW(NIM_SETFOCUS, &data(h));
                return;
            }
        }
    } else if event != NIN_SELECT && event != (NIN_SELECT | NINF_KEY) && event != WM_LBUTTONUP {
        return;
    }
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_meter_icon_renders_both_bars_and_preserves_transparency() {
        unsafe {
            let icon = Bars::new(Some(50.), Some(100.)).icon();
            assert!(!icon.is_null());
            let dc = CreateCompatibleDC(null_mut());
            assert!(!dc.is_null());
            let bitmap = CreateBitmap(SIZE, SIZE, 1, 32, null());
            assert!(!bitmap.is_null());
            let old = SelectObject(dc, bitmap);
            PatBlt(dc, 0, 0, SIZE, SIZE, WHITENESS);
            assert_ne!(
                DrawIconEx(dc, 0, 0, icon, SIZE, SIZE, 0, null_mut(), DI_NORMAL),
                0
            );
            let colors =
                [(0, 0), (8, 15), (8, 16), (22, 4), (22, 27)].map(|(x, y)| GetPixel(dc, x, y));
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            DestroyIcon(icon);
            assert_eq!(colors, [0xffffff, 0x5d4a34, 0xc3e458, 0xffad79, 0xffad79]);
        }
    }

    #[test]
    fn meter_separates_missing_idle_and_full_tracks() {
        let b = Bars::new(None, Some(0.));
        assert_ne!(b.pixel(8, 15), b.pixel(22, 15));
        let b = Bars::new(Some(50.), Some(100.));
        assert_eq!(b.pixel(0, 0), 0);
        assert_ne!(b.pixel(8, 15), b.pixel(8, 16));
        assert_eq!(b.pixel(22, 4), b.pixel(22, 27));
        assert_ne!(b.pixel(22, 27), b.pixel(8, 27));
        assert_eq!(Bars::new(Some(-1.), Some(101.)).0, [Some(0), Some(24)]);
    }
}
