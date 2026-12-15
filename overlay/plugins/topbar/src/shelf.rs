//! topbar: the dock's notch. A dock that got out of an app's way (it lies flat: see liquid::tilt) leaves a small tray at
//! the bottom edge of the screen: the icons of the apps that run, a dot under the one in front, and the time. Clicks go
//! through it, and it is gone while the dock stands or a fullscreen app runs. The pointer on it, or at the screen's
//! bottom edge as without the notch, stands the dock up again.
//!
//! Drawn like the island: GDI on an opaque canvas, the tray's outline from GDI+ as the mask that becomes the alpha.
//! The picture is kept and made again only when what it shows changes; fading with the dock costs one call a frame.
use super::*;
use std::hash::{Hash, Hasher};

const CLASS: &str = "topbar_shelf";
// logical px
const H: i32 = 18;
const ICON: i32 = 12;
const GAP: i32 = 5;
const PAD: i32 = 14; // from the tray's lower corners to what stands on it
const LEAN: i32 = 7; // how much shorter the far edge is at each end: the tray lies flat, seen from the front
const MAX_APPS: usize = 12;
const SOLID: f32 = 236.0; // of 255: the tray is a little see-through

struct State {
    hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    w: i32,
    h: i32,
    sig: u64,   // what the kept picture shows
    alpha: u8,  // how solid it is on screen now
    shown: bool,
    font: (HFONT, u32),
}

thread_local! {
    static ST: RefCell<State> = const { RefCell::new(State { hwnd: null_mut(), dc: null_mut(), bmp: null_mut(), w: 0, h: 0, sig: 0, alpha: 0, shown: false, font: (null_mut(), 0) }) };
}

/// The dock leaves a notch when it gets out of the way (the setting, and only for a dock at the bottom).
pub(crate) fn on() -> bool {
    mac_dock() && i18n::style::glass_cfg().shelf && !vert() && !at_top()
}

/// How much of the notch shows: all of it while the dock lies flat, nothing while it stands or a fullscreen app runs.
fn want() -> f32 {
    if !on() || FULLSCREEN.load(Relaxed) {
        return 0.0;
    }
    smooth(0.45, 1.0, lie(BAR_P.get())) // it comes as the dock is nearly down
}

/// The pointer is on the notch: pointing at it stands the dock up, like the screen's edge under it.
pub(crate) unsafe fn under(pt: POINT) -> bool {
    ST.with_borrow(|s| {
        if !s.shown {
            return false;
        }
        let left = (GetSystemMetrics(SM_CXSCREEN) - s.w) / 2;
        pt.x >= left && pt.x < left + s.w && pt.y >= GetSystemMetrics(SM_CYSCREEN) - s.h
    })
}

/// The apps that run, in the dock's order: their icon and whether the window in front is theirs.
unsafe fn running() -> Vec<(HICON, bool)> {
    let fg = GetForegroundWindow();
    BTNS.with_borrow(|b| {
        b.iter()
            .filter(|b| !b.wins.is_empty() && b.mon == 0)
            .take(MAX_APPS)
            .map(|b| {
                let ic = match b.pin {
                    Some(p) => PINS.with_borrow(|pins| pins.get(p).map_or(null_mut(), |p| p.icon)),
                    None => b.icon,
                };
                (ic, b.wins.contains(&fg))
            })
            .collect()
    })
}

/// Shows, fades or hides the notch for where the dock is now, and draws it again if the apps, the app in front or the
/// time changed. Called on every step of the dock's way down or up, once a second, and when another app comes to front.
pub(crate) unsafe fn update() {
    let a = (want() * SOLID) as u8;
    if a == 0 {
        ST.with_borrow_mut(|s| {
            if s.shown {
                ShowWindow(s.hwnd, SW_HIDE);
                (s.shown, s.alpha) = (false, 0);
            }
        });
        return;
    }
    if ST.with_borrow(|s| s.hwnd.is_null()) {
        let hi = GetModuleHandleW(null());
        let class = wide(CLASS);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: hi, lpszClassName: class.as_ptr(), ..zeroed() });
        // never takes a click: what is under it stays the app's
        let ex = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT;
        let h = CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), hi, null());
        if h.is_null() {
            return;
        }
        ST.with_borrow_mut(|s| s.hwnd = h);
    }
    let apps = running();
    let (time, _) = clock_texts();
    let p = pal();
    let mut hs = std::collections::hash_map::DefaultHasher::new();
    (apps.iter().map(|(i, f)| (*i as isize, *f)).collect::<Vec<_>>(), &time, SCALE.get().to_bits(), p.accent).hash(&mut hs);
    let sig = hs.finish() | 1;
    let fresh = ST.with_borrow(|s| s.sig != sig);
    if fresh {
        render(&apps, &time, p.accent);
        ST.with_borrow_mut(|s| s.sig = sig);
    }
    ST.with_borrow_mut(|s| {
        if s.dc.is_null() || (!fresh && s.alpha == a && s.shown) {
            return;
        }
        let dst = POINT { x: (GetSystemMetrics(SM_CXSCREEN) - s.w) / 2, y: GetSystemMetrics(SM_CYSCREEN) - s.h };
        let (size, src) = (SIZE { cx: s.w, cy: s.h }, POINT { x: 0, y: 0 });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: a, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(s.hwnd, null_mut(), &dst, &size, s.dc, &src, 0, &blend, ULW_ALPHA);
        if !s.shown {
            SetWindowPos(s.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        (s.shown, s.alpha) = (true, a);
    });
}

/// Another app may have put itself over the notch: on top again (no move, no size, no activation).
pub(crate) unsafe fn retop() {
    ST.with_borrow(|s| {
        if s.shown {
            SetWindowPos(s.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    });
}

/// The tray's outline: its near edge on the screen's edge, the far edge shorter, the far corners round.
unsafe fn tray(dc: HDC, inset: f32, w: f32, h: f32, lean: f32, d: f32, argb: u32) {
    let mut g: *mut GpGraphics = null_mut();
    if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    let (l, r, t) = (lean + inset, w - lean - inset, inset);
    windows_sys::Win32::Graphics::GdiPlus::GdipAddPathLine(path, inset, h, l, t + d / 2.0);
    GdipAddPathArc(path, l, t, d, d, 180.0, 90.0);
    GdipAddPathArc(path, r - d, t, d, d, 270.0, 90.0);
    windows_sys::Win32::Graphics::GdiPlus::GdipAddPathLine(path, r, t + d / 2.0, w - inset, h);
    GdipClosePathFigure(path);
    let mut br: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(argb, &mut br);
    GdipFillPath(g, br as *mut GpBrush, path);
    GdipDeleteBrush(br as *mut GpBrush);
    GdipDeletePath(path);
    GdipDeleteGraphics(g);
}

/// Draws the notch into a bitmap of its own, kept in the state for update() to show.
unsafe fn render(apps: &[(HICON, bool)], time: &str, accent: u32) {
    let key = SCALE.get().to_bits();
    let font = ST.with_borrow_mut(|s| {
        if s.font.0.is_null() || s.font.1 != key {
            if !s.font.0.is_null() {
                DeleteObject(s.font.0);
            }
            s.font = (CreateFontW(-sc(10), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, wide(winrust_common::style::sans_face()).as_ptr()), key);
        }
        s.font.0
    });
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (tw, _) = text_size(dc, font, time);
    let n = apps.len() as i32;
    let icons = n * sc(ICON) + (n - 1).max(0) * sc(GAP);
    let (w, h) = (sc(PAD) * 2 + icons + if n > 0 { sc(9) } else { 0 } + tw, sc(H));
    let (bmp, bits) = mac::dib(screen, w, h);
    ReleaseDC(null_mut(), screen);
    if bmp.is_null() || bits.is_null() {
        DeleteDC(dc);
        return;
    }
    SelectObject(dc, bmp);
    let px = std::slice::from_raw_parts_mut(bits, (w * h) as usize);

    // 1. the mask
    px.fill(0);
    let (lean, d) = (sc(LEAN) as f32, sc(10) as f32);
    tray(dc, 0.0, w as f32, h as f32, lean, d, 0xFFFF_FFFF);
    let mask: Vec<u8> = px.iter().map(|p| (p >> 8 & 0xFF) as u8).collect();

    // 2. a black tray with a lighter rim (the dock's glass would be unreadable this small), and what stands on it
    let dib_c = |c: u32| (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255); // COLORREF -> DIB pixel
    px.fill(dib_c(rgb(58, 58, 64)));
    let rim = sc(1).max(1) as f32;
    tray(dc, rim, w as f32, h as f32 + rim, lean, (d - rim).max(1.0), 0xFF00_0000 | dib_c(rgb(8, 8, 10)));
    SetBkMode(dc, TRANSPARENT as i32);
    let mut x = sc(PAD);
    let top = sc(2);
    for (ic, front) in apps {
        if !ic.is_null() {
            mac::draw_icon(dc, *ic, x as f32, top as f32, sc(ICON) as f32, 0.0);
        }
        if *front {
            let (dw, dh) = (sc(4).max(2), sc(2).max(1));
            let r = RECT { left: x + (sc(ICON) - dw) / 2, top: h - dh - sc(1), right: x + (sc(ICON) - dw) / 2 + dw, bottom: h - sc(1) };
            let b = CreateSolidBrush(accent);
            FillRect(dc, &r, b);
            DeleteObject(b);
        }
        x += sc(ICON) + sc(GAP);
    }
    if n > 0 {
        x += sc(9) - sc(GAP);
    }
    SelectObject(dc, font);
    text(dc, time, RECT { left: x, top: 0, right: w, bottom: h - sc(1) }, rgb(232, 232, 238), DT_LEFT);
    GdiFlush();

    // 3. coverage -> premultiplied alpha
    for (p, &c) in px.iter_mut().zip(mask.iter()) {
        let a = c as u32;
        let (r, g, b) = ((*p >> 16 & 255) * a / 255, (*p >> 8 & 255) * a / 255, (*p & 255) * a / 255);
        *p = a << 24 | r << 16 | g << 8 | b;
    }
    ST.with_borrow_mut(|s| {
        if !s.dc.is_null() {
            DeleteDC(s.dc);
            DeleteObject(s.bmp);
        }
        (s.dc, s.bmp, s.w, s.h) = (dc, bmp, w, h);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notch_comes_only_as_the_dock_is_nearly_down() {
        let notch = |p: f32| smooth(0.45, 1.0, lie(p));
        assert_eq!(notch(1.0), 0.0); // the dock stands
        assert_eq!(notch(0.5), 0.0); // half way: still only the dock
        assert!(notch(0.1) > 0.5);
        assert_eq!(notch(0.0), 1.0); // it lies flat
    }
}
