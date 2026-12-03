//! Declarações mínimas da API do Windows que o programa usa.
//!
//! Escrevemos à mão em vez de usar o crate `windows-sys`: ele exige a
//! ferramenta `dlltool` (MinGW) no alvo GNU, e só precisamos de poucas
//! funções. Ver DECISIONS.md.

#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HRGN = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type BOOL = i32;
pub type LPARAM = isize;
pub type HRESULT = i32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_THICKFRAME: u32 = 0x0004_0000;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const RGN_ERROR: i32 = 0;
pub const RGN_AND: i32 = 1;
pub const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
pub const DWMWA_CLOAKED: u32 = 14;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt_x: i32,
    pub pt_y: i32,
    pub lPrivate: u32,
}

pub const WM_QUIT: u32 = 0x0012;
pub const GA_ROOT: u32 = 2;
pub const OBJID_WINDOW: i32 = 0;
pub const CHILDID_SELF: i32 = 0;
pub const EVENT_OBJECT_DESTROY: u32 = 0x8001;
pub const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
pub const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

pub type WINEVENTPROC =
    unsafe extern "system" fn(hook: *mut c_void, evento: u32, hwnd: HWND, objeto: i32, filho: i32, thread: u32, tempo: u32);
pub type WNDENUMPROC = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;
pub type TIMERPROC = unsafe extern "system" fn(HWND, u32, usize, u32);
pub type PHANDLER_ROUTINE = unsafe extern "system" fn(u32) -> BOOL;

#[link(name = "user32")]
unsafe extern "system" {
    pub fn EnumWindows(callback: WNDENUMPROC, lparam: LPARAM) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub fn IsWindow(hwnd: HWND) -> BOOL;
    pub fn IsWindowVisible(hwnd: HWND) -> BOOL;
    pub fn IsIconic(hwnd: HWND) -> BOOL;
    pub fn IsZoomed(hwnd: HWND) -> BOOL;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn SetWindowRgn(hwnd: HWND, rgn: HRGN, redraw: BOOL) -> i32;
    pub fn GetWindowRgnBox(hwnd: HWND, rect: *mut RECT) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(monitor: HMONITOR, info: *mut MONITORINFO) -> BOOL;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn SetProcessDpiAwarenessContext(context: isize) -> BOOL;
    pub fn SetPropW(hwnd: HWND, name: *const u16, data: *mut c_void) -> BOOL;
    pub fn GetPropW(hwnd: HWND, name: *const u16) -> *mut c_void;
    pub fn RemovePropW(hwnd: HWND, name: *const u16) -> *mut c_void;
    pub fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    pub fn SetWinEventHook(
        evento_min: u32,
        evento_max: u32,
        modulo: *mut c_void,
        callback: WINEVENTPROC,
        processo: u32,
        thread: u32,
        flags: u32,
    ) -> *mut c_void;
    pub fn UnhookWinEvent(hook: *mut c_void) -> BOOL;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostThreadMessageW(thread: u32, msg: u32, wparam: usize, lparam: isize) -> BOOL;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, callback: TIMERPROC) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> HRGN;
    pub fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> HRGN;
    pub fn CombineRgn(destino: HRGN, a: HRGN, b: HRGN, modo: i32) -> i32;
    pub fn DeleteObject(obj: *mut c_void) -> BOOL;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn SetConsoleCtrlHandler(handler: PHANDLER_ROUTINE, add: BOOL) -> BOOL;
    pub fn GetCurrentThreadId() -> u32;
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

pub const DWMWA_NCRENDERING_POLICY: u32 = 2;
pub const DWMNCRP_USEWINDOWSTYLE: u32 = 0;
pub const DWMNCRP_DISABLED: u32 = 1;

type DwmAttributeFn = unsafe extern "system" fn(HWND, u32, *mut c_void, u32) -> HRESULT;

/// As funções da dwmapi.dll não têm biblioteca de importação no toolchain
/// GNU; por isso são carregadas em tempo de execução. Retorna 0 se a
/// função não existir.
fn funcao_dwm(nome: &std::ffi::CStr) -> usize {
    let dll: Vec<u16> = "dwmapi.dll\0".encode_utf16().collect();
    // SAFETY: strings terminadas em zero, como a API exige.
    unsafe {
        let modulo = LoadLibraryW(dll.as_ptr());
        if modulo.is_null() { 0 } else { GetProcAddress(modulo, nome.as_ptr().cast()) as usize }
    }
}

unsafe fn chamar_dwm(endereco: usize, hwnd: HWND, attr: u32, dado: *mut c_void, tamanho: u32) -> HRESULT {
    if endereco == 0 {
        return -1;
    }
    // SAFETY: o endereço veio de GetProcAddress para esta assinatura.
    unsafe {
        let f: DwmAttributeFn = std::mem::transmute(endereco);
        f(hwnd, attr, dado, tamanho)
    }
}

pub unsafe fn DwmGetWindowAttribute(hwnd: HWND, attr: u32, out: *mut c_void, size: u32) -> HRESULT {
    static FUNCAO: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let endereco = *FUNCAO.get_or_init(|| funcao_dwm(c"DwmGetWindowAttribute"));
    unsafe { chamar_dwm(endereco, hwnd, attr, out, size) }
}

pub unsafe fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, dado: *const c_void, size: u32) -> HRESULT {
    static FUNCAO: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let endereco = *FUNCAO.get_or_init(|| funcao_dwm(c"DwmSetWindowAttribute"));
    unsafe { chamar_dwm(endereco, hwnd, attr, dado as *mut c_void, size) }
}
