#![cfg(windows)]
#![allow(non_snake_case)]
//! Тонкий self-declared FFI к Win32 (стабильный C ABI).
use std::ffi::c_void;

pub type HWND = *mut c_void; pub type HANDLE = *mut c_void; pub type HICON = *mut c_void;
pub type HMENU = *mut c_void; pub type HGLOBAL = *mut c_void; pub type HINSTANCE = *mut c_void;
pub type WPARAM = usize; pub type LPARAM = isize; pub type LRESULT = isize;
pub type PCWSTR = *const u16; pub type BOOL = i32;

pub const HWND_MESSAGE: HWND = -3isize as *mut c_void;
pub const WM_DESTROY: u32 = 0x0002; pub const WM_COMMAND: u32 = 0x0111;
pub const WM_INPUT: u32 = 0x00FF; pub const WM_APP: u32 = 0x8000;
pub const WM_LBUTTONUP: u32 = 0x0202; pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_INPUTLANGCHANGEREQUEST: u32 = 0x0050;
pub const RIDEV_INPUTSINK: u32 = 0x100; pub const RID_INPUT: u32 = 0x10000003;
pub const RIM_TYPEKEYBOARD: u32 = 1; pub const RI_KEY_BREAK: u16 = 1;
pub const INPUT_KEYBOARD: u32 = 1; pub const KEYEVENTF_KEYUP: u32 = 2;
pub const VK_CONTROL: u16 = 0x11; pub const VK_SHIFT: u16 = 0x10;
pub const VK_LEFT: u16 = 0x25; pub const VK_C: u16 = 0x43; pub const VK_V: u16 = 0x56;
pub const CF_UNICODETEXT: u32 = 13; pub const GMEM_MOVEABLE: u32 = 2;
pub const NIM_ADD: u32 = 0; pub const NIM_MODIFY: u32 = 1; pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 1; pub const NIF_ICON: u32 = 2; pub const NIF_TIP: u32 = 4;
pub const MF_STRING: u32 = 0; pub const MF_SEPARATOR: u32 = 0x800;
pub const MF_CHECKED: u32 = 8; pub const MF_UNCHECKED: u32 = 0;
pub const TPM_RIGHTBUTTON: u32 = 2; pub const MB_OK: u32 = 0;
pub const IDI_APPLICATION: PCWSTR = 32512usize as *const u16;
pub const KLF_ACTIVATE: u32 = 1;
pub const INJECT_MAGIC: usize = 0x1A2B_3C4D;
pub const VK_MENU: u16 = 0x12;
pub const VK_LCONTROL: u16 = 0xA2;
pub const VK_LSHIFT: u16 = 0xA0;
pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
pub const VK_RIGHT: u16 = 0x27;
pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;
pub const SM_CXSMICON: i32 = 49;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const ULW_ALPHA: u32 = 2;
pub const SW_SHOW: i32 = 5;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WA_INACTIVE: usize = 0;
pub const VK_ESCAPE: u16 = 0x1B;
pub const DT_CENTER: u32 = 1; pub const DT_SINGLELINE: u32 = 0x20; pub const DT_NOCLIP: u32 = 0x100;
pub const TRANSPARENT_BK: i32 = 1;
pub const ANTIALIASED_QUALITY: u32 = 4;
pub const FW_MEDIUM: i32 = 500;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;

#[repr(C)] pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)] pub struct MSG { pub hwnd: HWND, pub message: u32, pub wParam: WPARAM, pub lParam: LPARAM, pub time: u32, pub pt: POINT }
#[repr(C)] pub struct RAWINPUTDEVICE { pub usUsagePage: u16, pub usUsage: u16, pub dwFlags: u32, pub hwndTarget: HWND }
#[repr(C)] pub struct RAWINPUTHEADER { pub dwType: u32, pub dwSize: u32, pub hDevice: HANDLE, pub wParam: WPARAM }
#[repr(C)] pub struct RAWKEYBOARD { pub MakeCode: u16, pub Flags: u16, pub Reserved: u16, pub VKey: u16, pub Message: u32, pub ExtraInformation: u32 }
// Регистрируем только клавиатуру, поэтому data читаем как keyboard.
#[repr(C)] pub struct RAWINPUT { pub header: RAWINPUTHEADER, pub keyboard: RAWKEYBOARD }
#[repr(C)] #[derive(Clone, Copy)] pub struct KEYBDINPUT { pub wVk: u16, pub wScan: u16, pub dwFlags: u32, pub time: u32, pub dwExtraInfo: usize }
#[repr(C)] #[derive(Clone, Copy)] pub struct MOUSEINPUT { pub dx: i32, pub dy: i32, pub mouseData: u32, pub dwFlags: u32, pub time: u32, pub dwExtraInfo: usize }
#[repr(C)] pub union INPUT_0 { pub mi: MOUSEINPUT, pub ki: KEYBDINPUT }
#[repr(C)] pub struct INPUT { pub r#type: u32, pub Anonymous: INPUT_0 }
#[repr(C)] pub struct WNDCLASSW {
    pub style: u32,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32, pub cbWndExtra: i32, pub hInstance: HINSTANCE, pub hIcon: HICON,
    pub hCursor: *mut c_void, pub hbrBackground: *mut c_void,
    pub lpszMenuName: PCWSTR, pub lpszClassName: PCWSTR,
}
#[repr(C)] pub struct NOTIFYICONDATAW {
    pub cbSize: u32, pub hWnd: HWND, pub uID: u32, pub uFlags: u32, pub uCallbackMessage: u32,
    pub hIcon: HICON, pub szTip: [u16; 128], pub dwState: u32, pub dwStateMask: u32,
    pub szInfo: [u16; 256], pub uTimeout: u32, pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32, pub guidItem: [u8; 16], pub hBalloonIcon: HICON,
}
#[repr(C)] pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[repr(C)] pub struct GUITHREADINFO {
    pub cbSize: u32, pub flags: u32,
    pub hwndActive: HWND, pub hwndFocus: HWND, pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND, pub hwndMoveSize: HWND, pub hwndCaret: HWND,
    pub rcCaret: RECT,
}
#[repr(C)] pub struct BITMAPINFOHEADER {
    pub biSize: u32, pub biWidth: i32, pub biHeight: i32, pub biPlanes: u16, pub biBitCount: u16,
    pub biCompression: u32, pub biSizeImage: u32, pub biXPelsPerMeter: i32, pub biYPelsPerMeter: i32,
    pub biClrUsed: u32, pub biClrImportant: u32,
}
#[repr(C)] pub struct BITMAPINFO { pub bmiHeader: BITMAPINFOHEADER, pub bmiColors: [u32; 1] }
#[repr(C)] pub struct ICONINFO { pub fIcon: BOOL, pub xHotspot: u32, pub yHotspot: u32, pub hbmMask: HANDLE, pub hbmColor: HANDLE }
#[repr(C)] pub struct SIZE { pub cx: i32, pub cy: i32 }
#[repr(C)] pub struct BLENDFUNCTION { pub BlendOp: u8, pub BlendFlags: u8, pub SourceConstantAlpha: u8, pub AlphaFormat: u8 }

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(c: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(ex: u32, class: PCWSTR, name: PCWSTR, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, inst: HINSTANCE, param: *mut c_void) -> HWND;
    pub fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn GetMessageW(m: *mut MSG, h: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(m: *const MSG) -> BOOL;
    pub fn DispatchMessageW(m: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn PostMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetForegroundWindow(h: HWND) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(m: HMENU, flags: u32, id: usize, text: PCWSTR) -> BOOL;
    pub fn TrackPopupMenu(m: HMENU, flags: u32, x: i32, y: i32, res: i32, h: HWND, r: *const c_void) -> BOOL;
    pub fn DestroyMenu(m: HMENU) -> BOOL;
    pub fn MessageBoxW(h: HWND, text: PCWSTR, cap: PCWSTR, t: u32) -> i32;
    pub fn LoadIconW(inst: HINSTANCE, name: PCWSTR) -> HICON;
    pub fn GetCursorPos(p: *mut POINT) -> BOOL;
    pub fn RegisterRawInputDevices(d: *const RAWINPUTDEVICE, n: u32, size: u32) -> BOOL;
    pub fn GetRawInputData(h: HANDLE, cmd: u32, data: *mut c_void, size: *mut u32, hdr: u32) -> u32;
    pub fn SendInput(n: u32, inputs: *mut INPUT, size: i32) -> u32;
    pub fn OpenClipboard(h: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn GetClipboardData(fmt: u32) -> HANDLE;
    pub fn SetClipboardData(fmt: u32, h: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> BOOL;
    pub fn GetWindowThreadProcessId(h: HWND, pid: *mut u32) -> u32;
    pub fn AttachThreadInput(attach: u32, to: u32, f: BOOL) -> BOOL;
    pub fn ActivateKeyboardLayout(hkl: HANDLE, flags: u32) -> HANDLE;
    pub fn IsClipboardFormatAvailable(fmt: u32) -> BOOL;
    pub fn GetKeyboardLayout(tid: u32) -> HANDLE;
    pub fn GetGUIThreadInfo(tid: u32, info: *mut GUITHREADINFO) -> BOOL;
    pub fn CreateIconIndirect(info: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(h: HICON) -> BOOL;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn UpdateLayeredWindow(h: HWND, dst_dc: HANDLE, dst: *const POINT, size: *const SIZE, src_dc: HANDLE, src: *const POINT, key: u32, bf: *const BLENDFUNCTION, flags: u32) -> BOOL;
    pub fn ShowWindow(h: HWND, cmd: i32) -> BOOL;
    pub fn DestroyWindow(h: HWND) -> BOOL;
    pub fn IsWindow(h: HWND) -> BOOL;
    pub fn SetCapture(h: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, ini: u32) -> BOOL;
    pub fn DrawTextW(hdc: HANDLE, text: *const u16, count: i32, rc: *mut RECT, fmt: u32) -> i32;

}
#[link(name = "kernel32")]
extern "system" {
    pub fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn QueryFullProcessImageNameW(h: HANDLE, flags: u32, name: *mut u16, size: *mut u32) -> BOOL;
    pub fn GetLastError() -> u32;
    pub fn GetModuleHandleW(name: PCWSTR) -> HINSTANCE;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> HGLOBAL;
    pub fn GlobalLock(h: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(h: HGLOBAL) -> BOOL;
    pub fn GlobalFree(h: HGLOBAL) -> HGLOBAL;
    pub fn GetCurrentThreadId() -> u32;
    pub fn AttachConsole(pid: u32) -> BOOL;
}
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(h: HWND, op: PCWSTR, file: PCWSTR, params: PCWSTR, dir: PCWSTR, show: i32) -> HINSTANCE;
}

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

pub type HKEY = *mut c_void;
pub const HKEY_CURRENT_USER: HKEY = 0x80000001usize as *mut c_void;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const REG_SZ: u32 = 1;
pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(key: HKEY, sub: PCWSTR, reserved: u32, class: PCWSTR, options: u32,
                           access: u32, sec: *mut c_void, result: *mut HKEY, disposition: *mut u32) -> i32;
    pub fn RegSetValueExW(key: HKEY, name: PCWSTR, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32;
    pub fn RegDeleteValueW(key: HKEY, name: PCWSTR) -> i32;
    pub fn RegQueryValueExW(key: HKEY, name: PCWSTR, reserved: *mut u32, ty: *mut u32, data: *mut u8, cb: *mut u32) -> i32;
    pub fn RegCloseKey(key: HKEY) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HANDLE) -> HANDLE;
    pub fn DeleteDC(hdc: HANDLE) -> BOOL;
    pub fn CreateDIBSection(hdc: HANDLE, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, section: HANDLE, offset: u32) -> HANDLE;
    pub fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> HANDLE;
    pub fn DeleteObject(h: HANDLE) -> BOOL;
    pub fn SelectObject(hdc: HANDLE, obj: HANDLE) -> HANDLE;
    pub fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, outp: u32, clip: u32, quality: u32, pitch: u32, face: PCWSTR) -> HANDLE;
    pub fn SetBkMode(hdc: HANDLE, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HANDLE, color: u32) -> u32;
    pub fn GdiFlush() -> BOOL;
}