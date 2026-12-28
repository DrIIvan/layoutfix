#![cfg(windows)]
use crate::config::Config;
use crate::ffi::*;
use crate::{autostart, clip, icon, log, proc, send, ui, win, Direction, LayoutTable, Side};
use std::cell::RefCell;
use std::ptr;
use std::time::{Duration, Instant};

const TRAY_MSG: u32 = WM_APP + 1;
const UNSUPPRESS_MSG: u32 = WM_APP + 2;
const ID_PAUSE: usize = 1; const ID_CLIP_AUTO: usize = 2; const ID_CLIP_RU: usize = 3;
const ID_CLIP_EN: usize = 4; const ID_AUTOSWITCH: usize = 5; const ID_EXIT: usize = 6;
const ID_EXCLUDE: usize = 7; const ID_EXCL_RESET: usize = 8; const ID_AUTOSTART: usize = 9;
const OPEN_UI_MSG: u32 = WM_APP + 3;
const ID_SETTINGS: usize = 10;

pub(crate) struct State {
    pub(crate) hwnd: HWND, pub(crate) table: LayoutTable, pub(crate) cfg: Config,
    pub(crate) paused: bool, pub(crate) suppress: bool, pub(crate) pending: bool,
    pub(crate) ctrl_down: bool, pub(crate) other_since: bool, pub(crate) last_tap: Option<Instant>,
    pub(crate) last_fg: HWND, pub(crate) icon: HICON,
}

thread_local! { pub(crate) static STATE: RefCell<Option<State>> = RefCell::new(None); }

pub(crate) fn refresh_icon(st: &mut State) {
    unsafe {
        if let Some(h) = icon::make(st.paused) {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = st.hwnd; nid.uID = 1; nid.uFlags = NIF_ICON; nid.hIcon = h;
            if Shell_NotifyIconW(NIM_MODIFY, &nid) != 0 {
                if !st.icon.is_null() { DestroyIcon(st.icon); }
                st.icon = h;
            } else { DestroyIcon(h); }
        }
    }
}

fn wait_text(ms: u64) -> Option<String> {
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < ms as u128 {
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

fn finish(st: &State) { unsafe { PostMessageW(st.hwnd, UNSUPPRESS_MSG, 0, 0); } }

fn trigger(st: &mut State) {
    if st.paused { log::log("trigger: paused"); return; }
    unsafe {
        let fg0 = GetForegroundWindow();
        let fg = if fg0 == st.hwnd && !st.last_fg.is_null() { st.last_fg } else { fg0 };
        // Исключения проверяем ДО任何 работы с буфером и инъекции.
        if let Some(name) = proc::exe_name(fg) {
            if st.cfg.is_excluded(&name) { log::log(&format!("excluded: {name}")); return; }
        }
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
        if st.cfg.auto_switch {
            let to_ru = st.table.target(&text, Direction::Auto) == Some(Side::Ru);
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

// Вызывается БЕЗ удержания borrow: TrackPopupMenu качает сообщения.
fn show_menu(hwnd: HWND, paused: bool, cfg: &Config, last_fg: HWND) -> HWND {
    unsafe {
        let prev = GetForegroundWindow();
        let remembered = if prev != hwnd && !prev.is_null() { prev } else { last_fg };
        let m = CreatePopupMenu();
        let pause = wide(if paused { "Продолжить" } else { "Пауза" });
        let auto = wide("Конвертировать буфер (авто)");
        let ru = wide("Конвертировать буфер → RU");
        let en = wide("Конвертировать буфер → EN");
        let sw = wide("Автопереключение раскладки");
        let target = proc::exe_name(remembered).unwrap_or_else(|| "текущее приложение".into());
        let excl = wide(&format!("Исключить: {target}"));
        let excl_reset = wide(&format!("Сбросить исключения ({})", cfg.exclusions.len()));
        let run = wide("Автозапуск с Windows");
        let settings = wide("Настройки…");
        let exit = wide("Выход");
        AppendMenuW(m, MF_STRING, ID_PAUSE, pause.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_CLIP_AUTO, auto.as_ptr());
        AppendMenuW(m, MF_STRING, ID_CLIP_RU, ru.as_ptr());
        AppendMenuW(m, MF_STRING, ID_CLIP_EN, en.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING | if cfg.auto_switch { MF_CHECKED } else { MF_UNCHECKED }, ID_AUTOSWITCH, sw.as_ptr());
        AppendMenuW(m, MF_STRING | if cfg.autostart { MF_CHECKED } else { MF_UNCHECKED }, ID_AUTOSTART, run.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_EXCLUDE, excl.as_ptr());
        AppendMenuW(m, MF_STRING, ID_EXCL_RESET, excl_reset.as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m, MF_STRING, ID_SETTINGS, settings.as_ptr());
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
                                let double = !st.other_since && st.last_tap.map_or(false,
                                                                                   |t| now.duration_since(t).as_millis() < st.cfg.double_tap_ms as u128);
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
            if ev == WM_LBUTTONUP {
                STATE.with(|s| { if let Some(st) = s.borrow().as_ref() { PostMessageW(st.hwnd, OPEN_UI_MSG, 0, 0); } });
            } else if ev == WM_RBUTTONUP {
                let (hwnd, paused, cfg, last_fg) = STATE.with(|s| {
                    let b = s.borrow(); let st = b.as_ref().unwrap();
                    (st.hwnd, st.paused, st.cfg.clone(), st.last_fg)
                });
                let new_fg = show_menu(hwnd, paused, &cfg, last_fg);
                STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() { st.last_fg = new_fg; } });
            }
            0
        }
        m if m == OPEN_UI_MSG => { ui::toggle(); 0 }
        WM_COMMAND => {
            let id = w & 0xFFFF;
            STATE.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    match id {
                        ID_PAUSE => { st.paused = !st.paused; refresh_icon(st); },
                        ID_CLIP_AUTO => convert_clipboard(st, Direction::Auto),
                        ID_CLIP_RU => convert_clipboard(st, Direction::ToRu),
                        ID_CLIP_EN => convert_clipboard(st, Direction::ToEn),
                        ID_AUTOSWITCH => { st.cfg.auto_switch = !st.cfg.auto_switch; st.cfg.save(); log::log(&format!("menu auto_switch={}", st.cfg.auto_switch)); }
                        ID_AUTOSTART => {
                            let want = !st.cfg.autostart;
                            if autostart::set(want) { st.cfg.autostart = want; st.cfg.save(); }
                            log::log(&format!("autostart want={want} ok={}", st.cfg.autostart == want));
                        }
                        ID_EXCLUDE => {
                            if let Some(name) = proc::exe_name(st.last_fg) {
                                if !st.cfg.is_excluded(&name) {
                                    st.cfg.exclusions.push(name.clone());
                                    st.cfg.save();
                                    log::log(&format!("excluded added: {name}"));
                                }
                            }
                        }
                        ID_EXCL_RESET => { st.cfg.exclusions.clear(); st.cfg.save(); log::log("exclusions cleared"); }
                        ID_SETTINGS => { PostMessageW(st.hwnd, OPEN_UI_MSG, 0, 0); }
                        ID_EXIT => {
                            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                            nid.hWnd = st.hwnd; nid.uID = 1;
                            Shell_NotifyIconW(NIM_DELETE, &nid);
                            if !st.icon.is_null() { DestroyIcon(st.icon); st.icon = ptr::null_mut(); }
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
        let app_icon = icon::make(false).unwrap_or_else(|| LoadIconW(ptr::null_mut(), IDI_APPLICATION));
        nid.hIcon = app_icon;
        let tip = wide("LayoutFix");
        nid.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(NIM_ADD, &nid);

        // Реестр — источник истины по автозапуску; синхронизируем конфиг.
        let mut cfg = Config::load();
        cfg.autostart = autostart::is_enabled();
        if cfg.autostart { autostart::set(true); } // перезаписываем Run текущим путём
        cfg.save();
        log::log(&format!("cfg auto_switch={} tap_ms={} excl={} autostart={}",
                          cfg.auto_switch, cfg.double_tap_ms, cfg.exclusions.len(), cfg.autostart));

        STATE.with(|s| *s.borrow_mut() = Some(State {
            hwnd, table: win::build_from_system().unwrap_or_else(LayoutTable::builtin_ru_en), cfg,
            paused: false, suppress: false, pending: false,
            ctrl_down: false, other_since: false, last_tap: None, last_fg: ptr::null_mut(), icon: app_icon,
        }));

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg); DispatchMessageW(&msg);
        }
        Shell_NotifyIconW(NIM_DELETE, &nid);
        msg.wParam as i32
    }
}