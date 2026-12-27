#![cfg(windows)]
use crate::ffi::*;
use crate::{clip, log, send, win, Direction, LayoutTable};
use std::cell::RefCell;
use std::ptr;
use std::time::{Duration, Instant};

const TRAY_MSG: u32 = WM_APP + 1;
const ID_PAUSE: usize = 1; const ID_CLIP_AUTO: usize = 2; const ID_CLIP_RU: usize = 3;
const ID_CLIP_EN: usize = 4; const ID_AUTOSWITCH: usize = 5; const ID_EXIT: usize = 6;
const DOUBLE_TAP_MS: u128 = 300;

struct State {
    hwnd: HWND, table: LayoutTable,
    paused: bool, auto_switch: bool, suppress: bool,
    ctrl_down: bool, other_since: bool, last_tap: Option<Instant>,
}

thread_local! { static STATE: RefCell<Option<State>> = RefCell::new(None); }

fn wait_text(ms: u64) -> Option<String> {
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < ms as u128 {
        if let Some(t) = clip::get_text() { if !t.is_empty() { return Some(t); } }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

fn restore(saved: Option<String>) {
    match saved { Some(s) => { clip::set_text(&s); }, None => { clip::empty(); } }
}

fn trigger(st: &mut State) {
    if st.paused { log::log("trigger: paused"); return; }
    unsafe {
        let fg = GetForegroundWindow();
        st.suppress = true;
        let saved = clip::get_text();
        clip::empty();
        let n1 = send::combo(&[VK_CONTROL], VK_C);
        let sel = wait_text(150);
        log::log(&format!("trigger fg={fg:?} saved_len={:?} send_c={n1} sel={sel:?}", saved.as_ref().map(|s| s.len())));
        let (text, n2, n3) = match sel {
            Some(t) => (t, 0, 0),
            None => {
                let a = send::combo(&[VK_CONTROL, VK_SHIFT], VK_LEFT);
                std::thread::sleep(Duration::from_millis(30));
                let b = send::combo(&[VK_CONTROL], VK_C);
                std::thread::sleep(Duration::from_millis(30));
                let t = wait_text(300);
                log::log(&format!("word send_left={a} send_c={b} has_text={} text={t:?}", clip::has_text()));
                match t {
                    Some(t) => (t, a, b),
                    None => { log::log("trigger: no text"); restore(saved); st.suppress = false; return; }
                }
            }
        };
        let converted = st.table.convert(&text, Direction::Auto);
        log::log(&format!("text={text:?} -> {converted:?} send_left={n2} send_c2={n3}"));
        if converted == text { restore(saved); st.suppress = false; return; }
        clip::set_text(&converted);
        let n4 = send::combo(&[VK_CONTROL], VK_V);
        log::log(&format!("send_v={n4}"));
        if st.auto_switch {
            let to_ru = text.chars().any(|c| c.is_alphabetic() && st.table.en_to_ru.contains_key(&c));
            let ok = match win::find_hkl(if to_ru { 0x0419 } else { 0x0409 }) {
                Some(h) => {
                    let fg_tid = GetWindowThreadProcessId(fg, ptr::null_mut());
                    let my_tid = GetCurrentThreadId();
                    let attached = AttachThreadInput(my_tid, fg_tid, 1);
                    let prev = ActivateKeyboardLayout(h.0, KLF_ACTIVATE);
                    if attached != 0 { AttachThreadInput(my_tid, fg_tid, 0); }
                    log::log(&format!("switch to_ru={to_ru} attached={attached} prev={prev:?}"));
                    !prev.is_null()
                }
                None => false,
            };
            log::log(&format!("switch ok={ok}"));
        }
        let conv = converted.clone(); let saved2 = saved.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            if clip::get_text().as_deref() == Some(conv.as_str()) { restore(saved2); log::log("clipboard restored"); }
        });
        std::thread::sleep(Duration::from_millis(50));
        st.suppress = false;
        st.ctrl_down = false; st.other_since = false; st.last_tap = None;
    }
}

fn convert_clipboard(st: &State, dir: Direction) {
    if let Some(t) = clip::get_text() {
        let c = st.table.convert(&t, dir);
        if c != t { clip::set_text(&c); }
    }
}

fn show_menu(st: &State) {
    unsafe {
        let m = CreatePopupMenu();
        let pause = wide(if st.paused { "Продолжить" } else { "Пауза" });
        let auto = wide("Конвертировать буфер (авто)");
        let ru = wide("Конвертировать буфер → RU");
        let en = wide("Конвертировать буфер → EN");
        let sw = wide("Автопереключение раскладки");
        let exit = wide("Выход");
        AppendMenuW(m, MF_STRING, ID_PAUSE, pause.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_CLIP_AUTO, auto.as_ptr());
        AppendMenuW(m, MF_STRING, ID_CLIP_RU, ru.as_ptr());
        AppendMenuW(m, MF_STRING, ID_CLIP_EN, en.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING | if st.auto_switch { MF_CHECKED } else { MF_UNCHECKED }, ID_AUTOSWITCH, sw.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_EXIT, exit.as_ptr());
        let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p);
        SetForegroundWindow(st.hwnd);
        TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, st.hwnd, ptr::null());
        DestroyMenu(m);
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            let mut size = 0u32;
            GetRawInputData(l as HANDLE, RID_INPUT, ptr::null_mut(), &mut size, std::mem::size_of::<RAWINPUTHEADER>() as u32);
            if size == 0 { return 0; }
            let mut buf = vec![0u8; size as usize];
            if GetRawInputData(l as HANDLE, RID_INPUT, buf.as_mut_ptr().cast(), &mut size, std::mem::size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return 0; }
            let ri = &*(buf.as_ptr() as *const RAWINPUT);
            if ri.header.dwType != RIM_TYPEKEYBOARD { return 0; }
            let kb = &ri.keyboard;
            let make = (kb.Flags & RI_KEY_BREAK) == 0;
            let vk = kb.VKey;
            if kb.ExtraInformation as usize == INJECT_MAGIC { return 0; }
            STATE.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    if log::on() {
                        let age = st.last_tap.map(|t| t.elapsed().as_millis());
                        log::log(&format!("input vk={vk:#04x} make={make} suppress={} ctrl_down={} other={} tap_age={age:?}", st.suppress, st.ctrl_down, st.other_since));
                    }
                    if st.suppress { return; }
                    if vk == VK_CONTROL {
                        if make {
                            if !st.ctrl_down {
                                let now = Instant::now();
                                let double = !st.other_since && st.last_tap.map_or(false, |t| now.duration_since(t).as_millis() < DOUBLE_TAP_MS);
                                st.ctrl_down = true;
                                if double { log::log("DOUBLE TAP"); st.last_tap = None; trigger(st); }
                                else { st.last_tap = Some(now); st.other_since = false; }
                            }
                        } else { st.ctrl_down = false; }
                    } else if make {
                        st.other_since = true; st.last_tap = None;
                    }
                }
            });
            0
        }
        m if m == TRAY_MSG => {
            let ev = (l as u32) & 0xFFFF;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                STATE.with(|s| { if let Some(st) = s.borrow().as_ref() { show_menu(st); } });
            }
            0
        }
        WM_COMMAND => {
            let id = w & 0xFFFF;
            STATE.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    match id {
                        ID_PAUSE => st.paused = !st.paused,
                        ID_CLIP_AUTO => convert_clipboard(st, Direction::Auto),
                        ID_CLIP_RU => convert_clipboard(st, Direction::ToRu),
                        ID_CLIP_EN => convert_clipboard(st, Direction::ToEn),
                        ID_AUTOSWITCH => st.auto_switch = !st.auto_switch,
                        ID_EXIT => {
                            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                            nid.hWnd = st.hwnd; nid.uID = 1;
                            Shell_NotifyIconW(NIM_DELETE, &nid);
                            PostQuitMessage(0);
                        }
                        _ => {}
                    }
                }
            });
            0
        }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, msg, w, l),
    }
}

pub fn run() -> i32 {
    unsafe {
        let inst = GetModuleHandleW(ptr::null());
        let class = wide("LayoutFixMsg");
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc); wc.hInstance = inst; wc.lpszClassName = class.as_ptr();
        let atom = RegisterClassW(&wc);
        let name = wide("LayoutFix");
        // Скрытое ОБЫЧНОЕ окно (не message-only): надёжная цель для RIDEV_INPUTSINK.
        let hwnd = CreateWindowExW(0, class.as_ptr(), name.as_ptr(), 0, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), inst, ptr::null_mut());
        let dev = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 6, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
        let reg = RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
        log::log(&format!("run atom={atom} hwnd={hwnd:?} raw_reg={reg} err={}", GetLastError()));

        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd; nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = TRAY_MSG;
        nid.hIcon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        let tip = wide("LayoutFix");
        nid.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(NIM_ADD, &nid);

        STATE.with(|s| *s.borrow_mut() = Some(State {
            hwnd, table: win::build_from_system().unwrap_or_else(LayoutTable::builtin_ru_en),
            paused: false, auto_switch: true, suppress: false,
            ctrl_down: false, other_since: false, last_tap: None,
        }));

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg); DispatchMessageW(&msg);
        }
        Shell_NotifyIconW(NIM_DELETE, &nid);
        msg.wParam as i32
    }
}