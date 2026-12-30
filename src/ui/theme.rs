use super::*;
use windows_sys::Win32::{
    Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE},
    System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        Shell::SetWindowSubclass,
    },
};
pub(super) const HEADER: usize = usize::MAX;
const fn color(hex: u32) -> u32 {
    hex.swap_bytes() >> 8
}
#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub dark: bool,
    pub contrast: bool,
    pub bg: u32,
    pub panel: u32,
    pub alt: u32,
    pub text: u32,
    pub muted: u32,
    pub line: u32,
    pub edge: u32,
    pub teal: u32,
    pub blue: u32,
    pub amber: u32,
    pub danger: u32,
    pub selected: u32,
    pub accent: u32,
    pub on_accent: u32,
}
impl Palette {
    // Windows pairs COLOR_HIGHLIGHT with COLOR_HIGHLIGHTTEXT. Neither
    // ordinary text nor an accent is guaranteed to contrast with it.
    pub fn selection_ink(&self, selected: bool, normal: u32) -> u32 {
        if selected && self.contrast {
            self.on_accent
        } else {
            normal
        }
    }

    pub(super) fn high_contrast(bg: u32, fg: u32, highlight: u32, ink: u32) -> Self {
        Self {
            dark: false,
            contrast: true,
            bg,
            panel: bg,
            alt: bg,
            text: fg,
            muted: fg,
            line: fg,
            edge: fg,
            teal: fg,
            blue: fg,
            amber: fg,
            danger: fg,
            selected: highlight,
            accent: highlight,
            on_accent: ink,
        }
    }

    pub fn new(dark: bool, contrast: bool) -> Self {
        if contrast {
            unsafe {
                return Self::high_contrast(
                    GetSysColor(COLOR_WINDOW),
                    GetSysColor(COLOR_WINDOWTEXT),
                    GetSysColor(COLOR_HIGHLIGHT),
                    GetSysColor(COLOR_HIGHLIGHTTEXT),
                );
            }
        }
        let pick = |day, night| color(if dark { night } else { day });
        Self {
            dark,
            contrast,
            bg: pick(0xf5f7fa, 0x11151c),
            panel: pick(0xffffff, 0x191f29),
            alt: pick(0xf9fafc, 0x1c232e),
            text: pick(0x162735, 0xeaf0f6),
            muted: pick(0x506273, 0xaabbd0),
            line: pick(0xe5eaf1, 0x28313f),
            edge: pick(0xc3d0db, 0x405063),
            teal: pick(0x00766b, 0x52dfbf),
            blue: pick(0x2c5bc1, 0x86b2ff),
            amber: pick(0x995407, 0xffc270),
            danger: pick(0xad2e3b, 0xff919b),
            selected: pick(0xccebe8, 0x164941),
            accent: pick(0x006e62, 0x55dfbf),
            on_accent: pick(0xffffff, 0x062b25),
        }
    }
}
pub(super) unsafe fn preference(override_dark: Option<bool>) -> Palette {
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, ptr(&mut hc) as *mut _, 0);
    let dark = override_dark.unwrap_or_else(|| {
        let mut light = 1u32;
        let mut size = 4;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut size,
        );
        status == 0 && light == 0
    });
    Palette::new(dark, hc.dwFlags & HCF_HIGHCONTRASTON != 0)
}
impl App {
    pub(super) unsafe fn install_visuals(&mut self) {
        for id in (OPTIONS..=FILTERS).chain(NAV..=THREADS) {
            if id != PATH && !self.c(id).is_null() {
                SetWindowSubclass(self.c(id), Some(super::paint::control_proc), id, 0);
            }
        }
        SetWindowSubclass(self.edit, Some(super::paint::control_proc), SEARCH, 0);
        SetWindowSubclass(self.header(), Some(super::paint::control_proc), HEADER, 0);
        self.set_colors();
    }
    pub(super) unsafe fn style_footer(&self, id: usize) {
        if id != PATH {
            SetWindowSubclass(self.c(id), Some(super::paint::control_proc), id, 0);
        }
        self.footer_tip(id);
    }
    unsafe fn footer_tip(&self, id: usize) {
        let label = match id {
            THREADS => w!("Inspect threads and wait chains (Ctrl+W)"),
            DETAILS => w!("Hide details"),
            ACTIONS => w!("Selected row actions (Shift+F10)"),
            _ => return,
        };
        if !self.tips.is_null() && !self.c(id).is_null() {
            self.add_tip(id, label);
        }
    }
    unsafe fn add_tip(&self, id: usize, label: *const u16) {
        let mut tool = TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            hwnd: self.h,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            uId: self.c(id) as usize,
            lpszText: label.cast_mut(),
            ..Default::default()
        };
        send(self.tips, TTM_ADDTOOLW, 0, ptr(&mut tool));
    }
    pub(super) unsafe fn install_tips(&mut self) {
        self.tips = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
            0,
            0,
            0,
            0,
            self.h,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if !self.tips.is_null() {
            for (id, label) in [
                (NAV, w!("Toggle navigation (F6)")),
                (NAV_FIRST, w!("All processes")),
                (NAV_FIRST + 1, w!("Not responding")),
                (PINNED, w!("Pinned processes")),
                (NAV_FIRST + 3, w!("Find a window (Ctrl+J)")),
                (NAV_FIRST + 4, w!("App history")),
                (NAV_FIRST + 5, w!("Recent exits")),
                (NAV_FIRST + 6, w!("Performance")),
                (NAV_FIRST + 7, w!("CPU history")),
                (NAV_FIRST + 8, w!("Disk and network")),
                (NAV_FIRST + 9, w!("GPU monitor")),
                (NAV_FIRST + 10, w!("Startup apps")),
                (NAV_FIRST + 11, w!("Services")),
                (NAV_FIRST + 12, w!("Users")),
                (OPTIONS, w!("More options — appearance and window settings")),
                (BACK, w!("Back to processes (Esc)")),
                (
                    FILTERS,
                    w!("Quick filters (Ctrl+K)  ·  Next match (F3)  ·  Previous (Shift+F3)"),
                ),
                (CLEAR, w!("Clear search (Esc)")),
            ] {
                self.add_tip(id, label);
            }
            for id in [THREADS, DETAILS, ACTIONS] {
                self.footer_tip(id);
            }
        }
    }
    pub(super) unsafe fn header(&self) -> HWND {
        send(self.list, LVM_GETHEADER, 0, 0) as HWND
    }
    pub(super) unsafe fn apply_theme(&mut self) {
        self.theme = preference(self.override_dark);
        self.set_colors();
    }
    unsafe fn set_colors(&self) {
        let t = self.theme;
        self.update_control_style();
        let dark = i32::from(t.dark);
        DwmSetWindowAttribute(
            self.h,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark as *const i32).cast(),
            4,
        );
        SetWindowTheme(
            self.list,
            if t.dark {
                w!("DarkMode_Explorer")
            } else {
                w!("Explorer")
            },
            null(),
        );
        send(self.list, LVM_SETBKCOLOR, 0, t.panel as isize);
        send(self.list, LVM_SETTEXTBKCOLOR, 0, t.panel as isize);
        send(self.list, LVM_SETTEXTCOLOR, 0, t.text as isize);
        for hwnd in self.controls.into_iter().filter(|h| !h.is_null()) {
            InvalidateRect(hwnd, null(), 1);
        }
        if let Some(edit) = self.command_edit() {
            InvalidateRect(edit, null(), 1);
        }
        InvalidateRect(self.header(), null(), 1);
        InvalidateRect(self.h, null(), 0);
    }
}
