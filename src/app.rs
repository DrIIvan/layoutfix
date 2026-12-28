#![cfg(windows)]
use crate::ffi::*;
use crate::{clip, log, send, win, Direction, LayoutTable, Side};
use std::cell::RefCell;
use std::ptr;
use std::time::{Duration, Instant};

const TRAY_MSG: u32 = WM_APP + 1;
const UNSUPPRESS_MSG: u32 = WM_APP + 2;
const ID_PAUSE: usize = 1; const ID_CLIP_AUTO: usize = 2; const ID_CLIP_RU: usize = 3;
const ID_CLIP_EN: usize = 4; const ID_AUTOSWITCH: usize = 5; const ID_EXIT: usize = 6;
const DOUBLE_TAP_MS: u128 = 300;
const VK_RIGHT: u16 = 0x27;

struct State {
    hwnd: HWND, table: LayoutTable,
    paused: bool, auto_switch: bool, suppress: bool, pending: bool,
    ctrl_down: bool, other_since: bool, last_tap: Option<Instant>,
    last_fg: HWND,
}

thread_local! { static STATE: RefCell<Option<State>> = RefCell::new(None); }

fn wait_text(ms: u64) -> Option<String> {
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < ms as u128 {
        // Не открываем буфер, пока в нём нет текста: иначе мешаем приложению копировать.
        if clip::has_text() {
            if let Some(t) = clip::get_text() { if !t.is_empty() { return Some(t); } }
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    None
}

fn restore(saved: Option<String>) {
    match saved { Some(s) => { clip::set_text(&s); }, None => { clip::empty(); } }
}

// Снимаем suppress posted-сообщением: все синтетические WM_INPUT уже в очереди перед ним.
fn finish(st: &State) { unsafe { PostMessageW(st.hwnd, UNSUPPRESS_MSG, 0, 0); } }

fn trigger(st: &mut State) {
    if st.paused { log::log("trigger: paused"); return; }
    unsafe {
        let fg = GetForegroundWindow();
        // Если фокус на нашем же окне (после трея) — берём последнее внешнее.
        let fg = if fg == st.hwnd && !st.last_fg.is_null() { st.last_fg } else { fg };
        st.suppress = true;
        let saved = clip::get_text();
        clip::empty();
        let n1 = send::combo(&[VK_LCONTROL], VK_C);
        let sel = wait_text(150);
        log::log(&format!("trigger fg={fg:?} saved_len={:?} send_c={n1} sel={sel:?}", saved.as_ref().map(|s| s.len())));
        let (text, n2, n3) = match sel {
            Some(t) => (t, 0, 0),
            None => {
                let a = send::combo(&[VK_LCONTROL, VK_LSHIFT], VK_LEFT);
                std::thread::sleep(Duration::from_millis(80));
                let b = send::combo(&[VK_LCONTROL], VK_C);
                let mut t = wait_text(250);
                if t.is_none() {
                    let b2 = send::combo(&[VK_LCONTROL], VK_C);
                    log::log(&format!("word retry send_c={b2}"));
                    t = wait_text(250);
                }
                log::log(&format!("word send_left={a} send_c={b} has_text={} text={t:?}", clip::has_text()));
                match t {
                    Some(t) => (t, a, b),
                    None => { log::log("trigger: no text"); restore(saved); finish(st); return; }
                }
            }
        };
        let converted = st.table.convert(&text, Direction::Auto);
        log::log(&format!("text={text:?} -> {converted:?} send_left={n2} send_c2={n3}"));
        if converted == text { send::combo(&[], VK_RIGHT); restore(saved); finish(st); return; }
        clip::set_text(&converted);
        let n4 = send::combo(&[VK_LCONTROL], VK_V);
        log::log(&format!("send_v={n4}"));
        if st.auto_switch {
            let to_ru = st.table.target(&text, Direction::Auto) == Some(Side::Ru);
            // Текст был набран в неверной раскладке → текущая = исходная, один toggle попадает в цель.
            send::tap_mods(&[VK_MENU, VK_SHIFT]);
            log::log(&format!("switch to_ru={to_ru} toggled=true"));
        }
        let conv = converted.clone(); let saved2 = saved.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            if clip::get_text().as_deref() == Some(conv.as_str()) { restore(saved2); log::log("clipboard restored"); }
        });
        finish(st);
    }
}

fn convert_clipboard(st: &State, dir: Direction) {
    if let Some(t) = clip::get_text() {
        let c = st.table.convert(&t, dir);
        if c != t { clip::set_text(&c); }
    }
}

// Вызывается БЕЗ удержания borrow: TrackPopupMenu качает сообщения (иначе вложенный WM_INPUT паникует).
// Возвращает окно, которому вернуть фокус после меню.
fn show_menu(hwnd: HWND, paused: bool, auto_switch: bool, last_fg: HWND) -> HWND {
    unsafe {
        let prev = GetForegroundWindow();
        let remembered = if prev != hwnd && !prev.is_null() { prev } else { last_fg };
        let m = CreatePopupMenu();
        let pause = wide(if paused { "Продолжить" } else { "Пауза" });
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
        AppendMenuW(m, MF_STRING | if auto_switch { MF_CHECKED } else { MF_UNCHECKED }, ID_AUTOSWITCH, sw.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_EXIT, exit.as_ptr());
        let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, ptr::null());
        DestroyMenu(m);
        if !remembered.is_null() { SetForegroundWindow(remembered); }
        remembered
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
            if kb.ExtraInformation as usize == INJECT_MAGIC { return 0; }
            let make = (kb.Flags & RI_KEY_BREAK) == 0;
            let vk = kb.VKey;
            STATE.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    if st.suppress { return; }
                    if log::on() {
                        let age = st.last_tap.map(|t| t.elapsed().as_millis());
                        log::log(&format!("input vk={vk:#04x} make={make} ctrl_down={} other={} tap_age={age:?}", st.ctrl_down, st.other_since));
                    }
                    if vk == VK_CONTROL {
                        if make {
                            if !st.ctrl_down {
                                let now = Instant::now();
                                let double = !st.other_since && st.last_tap.map_or(false, |t| now.duration_since(t).as_millis() < DOUBLE_TAP_MS);
                                st.ctrl_down = true;
                                if double { log::log("DOUBLE TAP (armed)"); st.last_tap = None; st.pending = true; }
                                else { st.last_tap = Some(now); st.other_since = false; }
                            }
                        } else {
                            st.ctrl_down = false;
                            if st.pending { st.pending = false; trigger(st); }
                        }
                    } else if make {
                        st.other_since = true; st.last_tap = None;
                    }
                }
            });
            0
        }
        m if m == UNSUPPRESS_MSG => {
            STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() {
                st.suppress = false; st.ctrl_down = false; st.other_since = false; st.last_tap = None; st.pending = false;
            }});
            0
        }
        m if m == TRAY_MSG => {
            let ev = (l as u32) & 0xFFFF;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                // Снимаем данные и отпускаем borrow ДО модального меню.
                let (hwnd, paused, auto_switch, last_fg) = STATE.with(|s| {
                    let b = s.borrow();
                    let st = b.as_ref().unwrap();
                    (st.hwnd, st.paused, st.auto_switch, st.last_fg)
                });
                let new_fg = show_menu(hwnd, paused, auto_switch, last_fg);
                STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() { st.last_fg = new_fg; } });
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
            paused: false, auto_switch: true, suppress: false, pending: false,
            ctrl_down: false, other_since: false, last_tap: None, last_fg: ptr::null_mut(),
        }));

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg); DispatchMessageW(&msg);
        }
        Shell_NotifyIconW(NIM_DELETE, &nid);
        msg.wParam as i32
    }
}