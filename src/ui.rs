#![cfg(windows)]
//! Окно настроек «Капсула»: рисуем сами (SDF + AA) в layered-окно.
//! Живёт только пока открыто; в простое — лишь иконка в трее.
use crate::app::{refresh_icon, STATE};
use crate::config::Config;
use crate::ffi::*;
use crate::log;
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr;

const W: i32 = 136; const H: i32 = 420; const M: i32 = 12;
const RING_R: f32 = 28.0; const RING_T: f32 = 4.0;
const NODE_CY: [f32; 3] = [68.0, 164.0, 260.0];
const GEAR_CY: f32 = 348.0; const GEAR_R: f32 = 20.0;
pub const TAP_MIN: u64 = 50; pub const TAP_MAX: u64 = 600;

const CAPSULE: [f32; 3] = [0.043, 0.043, 0.051];
const TRACK: [f32; 3] = [0.165, 0.176, 0.192];
const ORANGE: [f32; 3] = [1.0, 0.353, 0.212];
const GREEN: [f32; 3] = [0.184, 0.902, 0.655];
const YELLOW: [f32; 3] = [0.949, 0.835, 0.039];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

struct Ui { hwnd: HWND, x: i32, y: i32, drag: bool, class_done: bool }
thread_local! { static UI: RefCell<Ui> = RefCell::new(Ui { hwnd: ptr::null_mut(), x: 0, y: 0, drag: false, class_done: false }); }

fn over(dst: &mut [f32; 4], c: [f32; 3], a: f32) {
    if a <= 0.0 { return; }
    let ia = 1.0 - a;
    for k in 0..3 { dst[k] = c[k] * a + dst[k] * ia; }
    dst[3] = a + dst[3] * ia;
}
fn aa(d: f32) -> f32 { (0.5 - d).clamp(0.0, 1.0) }
fn sdf_capsule(px: f32, py: f32, cx: f32, cy: f32, w: f32, h: f32) -> f32 {
    let r = w * 0.5;
    let qx = (px - cx).abs() - w * 0.5 + r;
    let qy = (py - cy).abs() - h * 0.5 + r;
    let ox = qx.max(0.0); let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}
fn frac_of(tap: u64) -> f32 {
    ((tap.saturating_sub(TAP_MIN)) as f32 / (TAP_MAX - TAP_MIN) as f32).clamp(0.0, 1.0)
}

unsafe fn paint(hwnd: HWND, x: i32, y: i32, paused: bool, auto_switch: bool, tap: u64) {
    let hdc = CreateCompatibleDC(ptr::null_mut());
    if hdc.is_null() { return; }
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H;
    bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut c_void = ptr::null_mut();
    let hbmp = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
    if hbmp.is_null() || bits.is_null() { DeleteDC(hdc); return; }
    let px = std::slice::from_raw_parts_mut(bits as *mut u8, (W * H * 4) as usize);

    let (cx, cy) = (W as f32 * 0.5, H as f32 * 0.5);
    let (cw, ch) = ((W - 2 * M) as f32, (H - 2 * M) as f32);
    let tau = 2.0 * std::f32::consts::PI;
    let cols = [ORANGE, GREEN, YELLOW];
    let fills = [if paused { 0.0 } else { 1.0 }, frac_of(tap), if auto_switch { 1.0 } else { 0.0 }];

    for yy in 0..H {
        for xx in 0..W {
            let pxf = xx as f32 + 0.5; let pyf = yy as f32 + 0.5;
            let d = sdf_capsule(pxf, pyf, cx, cy, cw, ch);
            let mut acc = [0f32; 4];
            if d > 0.0 { over(&mut acc, [0.0, 0.0, 0.0], (-d / 8.0).exp() * 0.30); }
            over(&mut acc, CAPSULE, aa(d));
            for i in 0..3 {
                let dx = pxf - cx; let dy = pyf - NODE_CY[i];
                let dist = (dx * dx + dy * dy).sqrt();
                let ra = aa((dist - (RING_R - RING_T * 0.5)).abs() - RING_T * 0.5);
                if ra > 0.0 {
                    let mut f = dx.atan2(-dy) / tau; if f < 0.0 { f += 1.0; }
                    let col = if f <= fills[i] { cols[i] } else { TRACK };
                    over(&mut acc, col, ra);
                }
                let dot = if i == 1 { 5.0 } else if fills[i] > 0.0 { 5.0 } else { 4.0 };
                let dc = if i == 1 || fills[i] > 0.0 { cols[i] } else { TRACK };
                over(&mut acc, dc, aa(dist - dot));
            }
            let gx = pxf - cx; let gy = pyf - GEAR_CY;
            let gd = (gx * gx + gy * gy).sqrt();
            over(&mut acc, WHITE, aa((gd - GEAR_R).abs() - 1.0) * 0.85);
            let o = ((yy * W + xx) * 4) as usize;
            let a = acc[3];
            if a > 0.0 {
                px[o]     = (acc[2] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                px[o + 1] = (acc[1] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                px[o + 2] = (acc[0] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                px[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            } else { px[o] = 0; px[o + 1] = 0; px[o + 2] = 0; px[o + 3] = 0; }
        }
    }

    let oldbmp = SelectObject(hdc, hbmp);
    let face = wide("Golos Text"); // нет в системе — GDI подставит ближайший
    let font = CreateFontW(-13, 0, 0, 0, FW_MEDIUM, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY, 0, face.as_ptr());
    let oldfont = SelectObject(hdc, font);
    SetBkMode(hdc, TRANSPARENT_BK);
    SetTextColor(hdc, 0x00FF_FFFF);
    let labels = [
        wide(if paused { "ПАУЗА" } else { "ВКЛ" }),
        wide(&format!("{tap} МС")),
        wide(if auto_switch { "ВКЛ" } else { "ВЫКЛ" }),
    ];
    for i in 0..3 {
        let mut rc = RECT { left: 0, top: (NODE_CY[i] + 34.0) as i32, right: W, bottom: (NODE_CY[i] + 54.0) as i32 };
        DrawTextW(hdc, labels[i].as_ptr(), -1, &mut rc, DT_CENTER | DT_SINGLELINE | DT_NOCLIP);
    }
    let gear = wide("{ }");
    let mut grc = RECT { left: 0, top: (GEAR_CY - 9.0) as i32, right: W, bottom: (GEAR_CY + 11.0) as i32 };
    DrawTextW(hdc, gear.as_ptr(), -1, &mut grc, DT_CENTER | DT_SINGLELINE | DT_NOCLIP);
    let cap = wide("CONFIG");
    let mut crc = RECT { left: 0, top: (GEAR_CY + 26.0) as i32, right: W, bottom: (GEAR_CY + 46.0) as i32 };
    DrawTextW(hdc, cap.as_ptr(), -1, &mut crc, DT_CENTER | DT_SINGLELINE | DT_NOCLIP);
    SelectObject(hdc, oldfont); DeleteObject(font);
    GdiFlush();

    // GDI обнуляет альфу у глифов — возвращаем непрозрачность, иначе текст невидим.
    for o in (0..px.len()).step_by(4) {
        if px[o + 3] == 0 && (px[o] | px[o + 1] | px[o + 2]) != 0 { px[o + 3] = 255; }
    }

    let dst = POINT { x, y }; let src = POINT { x: 0, y: 0 }; let size = SIZE { cx: W, cy: H };
    let bf = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
    UpdateLayeredWindow(hwnd, ptr::null_mut(), &dst, &size, hdc, &src, 0, &bf, ULW_ALPHA);
    SelectObject(hdc, oldbmp); DeleteObject(hbmp); DeleteDC(hdc);
}

fn snapshot() -> Option<(bool, bool, u64)> {
    STATE.with(|s| s.borrow().as_ref().map(|st| (st.paused, st.cfg.auto_switch, st.cfg.double_tap_ms)))
}
fn repaint() {
    let (hwnd, x, y) = UI.with(|u| { let u = u.borrow(); (u.hwnd, u.x, u.y) });
    if hwnd.is_null() { return; }
    if let Some((p, a, t)) = snapshot() { unsafe { paint(hwnd, x, y, p, a, t); } }
}
fn close() {
    let h = UI.with(|u| { let mut u = u.borrow_mut(); let h = u.hwnd; u.hwnd = ptr::null_mut(); u.drag = false; h });
    if !h.is_null() { unsafe { DestroyWindow(h); } }
}

unsafe extern "system" fn ui_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE if (w & 0xFFFF) == WA_INACTIVE => { close(); 0 }
        WM_KEYDOWN if w == VK_ESCAPE as usize => { close(); 0 }
        WM_LBUTTONDOWN | WM_MOUSEMOVE => {
            let x = (l & 0xFFFF) as i16 as f32;
            let y = ((l >> 16) & 0xFFFF) as i16 as f32;
            let cx = W as f32 * 0.5;
            let drag = UI.with(|u| u.borrow().drag);
            let on_tap = {
                let dx = x - cx; let dy = y - NODE_CY[1];
                (dx * dx + dy * dy).sqrt() <= RING_R + 8.0
            };
            if msg == WM_LBUTTONDOWN {
                for i in [0usize, 2] {
                    let dx = x - cx; let dy = y - NODE_CY[i];
                    if (dx * dx + dy * dy).sqrt() <= RING_R + 6.0 {
                        STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() {
                            if i == 0 {
                                st.paused = !st.paused;
                                refresh_icon(st);
                                log::log(&format!("ui pause={}", st.paused));
                            } else {
                                st.cfg.auto_switch = !st.cfg.auto_switch;
                                st.cfg.save();
                                log::log(&format!("ui auto_switch={}", st.cfg.auto_switch));
                            }
                        }});
                        repaint();
                        return 0;
                    }
                }
                let gx = x - cx; let gy = y - GEAR_CY;
                if (gx * gx + gy * gy).sqrt() <= GEAR_R + 6.0 {
                    if let Some(p) = Config::path() {
                        let op = wide("open"); let f = wide(&p.to_string_lossy());
                        ShellExecuteW(ptr::null_mut(), op.as_ptr(), f.as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
                    }
                    return 0;
                }
                if on_tap { UI.with(|u| u.borrow_mut().drag = true); SetCapture(h); }
            }
            if on_tap && drag {
                let dx = x - cx; let dy = y - NODE_CY[1];
                let mut f = dx.atan2(-dy) / (2.0 * std::f32::consts::PI);
                if f < 0.0 { f += 1.0; }
                let raw = TAP_MIN as f32 + f * (TAP_MAX - TAP_MIN) as f32;
                let tap = ((raw / 10.0).round() as u64 * 10).clamp(TAP_MIN, TAP_MAX);
                STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() { st.cfg.double_tap_ms = tap; } });
                repaint();
            }
            0
        }
        WM_LBUTTONUP => {
            let was = UI.with(|u| { let mut u = u.borrow_mut(); let d = u.drag; u.drag = false; d });
            if was {
                ReleaseCapture();
                STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() {
                    st.cfg.save();
                    log::log(&format!("ui tap_ms={}", st.cfg.double_tap_ms));
                } });
            }
            0
        }
        _ => DefWindowProcW(h, msg, w, l),
    }
}

pub fn toggle() {
    let open = UI.with(|u| {
        let h = u.borrow().hwnd;
        !h.is_null() && unsafe { IsWindow(h) != 0 }
    });
    if open { close(); return; }
    unsafe {
        let inst = GetModuleHandleW(ptr::null());
        let class = wide("LayoutFixUI");
        UI.with(|u| {
            let mut u = u.borrow_mut();
            if !u.class_done {
                let mut wc: WNDCLASSW = std::mem::zeroed();
                wc.lpfnWndProc = Some(ui_proc); wc.hInstance = inst; wc.lpszClassName = class.as_ptr();
                RegisterClassW(&wc);
                u.class_done = true;
            }
        });
        let mut wa: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
        let x = wa.right - W - 16;
        let y = wa.bottom - H - 16;
        let name = wide("LayoutFix");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class.as_ptr(), name.as_ptr(), WS_POPUP,
            x, y, W, H, ptr::null_mut(), ptr::null_mut(), inst, ptr::null_mut());
        if hwnd.is_null() { return; }
        UI.with(|u| { let mut u = u.borrow_mut(); u.hwnd = hwnd; u.x = x; u.y = y; });
        repaint();
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}