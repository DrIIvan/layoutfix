#![cfg(windows)]
//! Иконка трея: узел-кольцо дизайн-системы, увеличенный до всего бокса.
//! Рендер в реальном размере трея (16/20/24) с 4× суперсэмплингом — без мыльного downscale.
use crate::ffi::*;
use std::ffi::c_void;
use std::ptr;

const ORANGE: [f32; 3] = [1.0, 0.353, 0.212];  // #FF5A36
const TRACK: [f32; 3] = [0.478, 0.498, 0.529]; // #7A7F87 — читается на тёмном и светлом трее
const ARC: f32 = 1.0;
const SS: i32 = 4;

const R_OUT: f32 = 0.46;   // внешний радиус кольца (доля бокса)
const THICK: f32 = 0.19;   // толщина штриха
const DOT_R: f32 = 0.13;   // радиус центральной точки

fn over(dst: &mut [f32; 4], c: [f32; 3], a: f32) {
    if a <= 0.0 { return; }
    let ia = 1.0 - a;
    for k in 0..3 { dst[k] = c[k] * a + dst[k] * ia; }
    dst[3] = a + dst[3] * ia;
}

fn aa(d: f32) -> f32 { (0.5 - d).clamp(0.0, 1.0) }

/// Премноженная RGBA в буфер n×n.
fn render_hi(px: &mut [f32], n: i32, paused: bool) {
    let nf = n as f32;
    let c = nf * 0.5;
    let thick = nf * THICK;
    let r_mid = nf * R_OUT - thick * 0.5;
    let dot_r = nf * DOT_R;
    let tau = 2.0 * std::f32::consts::PI;
    for y in 0..n {
        for x in 0..n {
            let dx = x as f32 + 0.5 - c;
            let dy = y as f32 + 0.5 - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let mut acc = [0f32; 4];
            let ring_a = aa((dist - r_mid).abs() - thick * 0.5);
            if ring_a > 0.0 {
                let mut f = dx.atan2(-dy) / tau; // 0 на 12 часах, по часовой
                if f < 0.0 { f += 1.0; }
                let col = if !paused && f <= ARC { ORANGE } else { TRACK };
                over(&mut acc, col, ring_a);
            }
            over(&mut acc, if paused { TRACK } else { ORANGE }, aa(dist - dot_r));
            let i = ((y * n + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&acc);
        }
    }
}

pub fn make(paused: bool) -> Option<HICON> {
    unsafe {
        let mut s = GetSystemMetrics(SM_CXSMICON);
        if s <= 0 { s = 16; }
        if s > 64 { s = 64; }
        let n = s * SS;

        let mut hi = vec![0f32; (n * n * 4) as usize];
        render_hi(&mut hi, n, paused);

        // Box-filter SS×SS → точный размер трея, 1:1 без масштабирования Windows.
        let mut px = vec![0u8; (s * s * 4) as usize];
        let inv = 1.0 / (SS * SS) as f32;
        for y in 0..s {
            for x in 0..s {
                let mut acc = [0f32; 4];
                for jy in 0..SS {
                    for jx in 0..SS {
                        let i = (((y * SS + jy) * n + (x * SS + jx)) * 4) as usize;
                        for k in 0..4 { acc[k] += hi[i + k]; }
                    }
                }
                for k in 0..4 { acc[k] *= inv; }
                let a = acc[3];
                let o = ((y * s + x) * 4) as usize;
                if a > 0.0 {
                    px[o]     = (acc[2] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                    px[o + 1] = (acc[1] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                    px[o + 2] = (acc[0] / a * 255.0).round().clamp(0.0, 255.0) as u8;
                    px[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }

        let hdc = CreateCompatibleDC(ptr::null_mut());
        if hdc.is_null() { return None; }
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = s;
        bmi.bmiHeader.biHeight = -s; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut c_void = ptr::null_mut();
        let hbmp = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if hbmp.is_null() || bits.is_null() { DeleteDC(hdc); return None; }
        ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u8, px.len());

        let stride = ((s + 31) / 32) * 4;
        let zeros = vec![0u8; (stride * s) as usize];
        let hmask = CreateBitmap(s, s, 1, 1, zeros.as_ptr() as *const c_void);

        let ii = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: hmask, hbmColor: hbmp };
        let hicon = CreateIconIndirect(&ii);

        DeleteObject(hbmp);
        if !hmask.is_null() { DeleteObject(hmask); }
        DeleteDC(hdc);
        if hicon.is_null() { None } else { Some(hicon) }
    }
}