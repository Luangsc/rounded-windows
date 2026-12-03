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

pub const GA_ROOT: u32 = 2;
pub const OBJID_WINDOW: i32 = 0;
pub const CHILDID_SELF: i32 = 0;
pub const EVENT_OBJECT_DESTROY: u32 = 0x8001;
pub const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
pub const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

// ---------- janela escondida, bandeja, menu e ícone ----------

pub type HICON = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HMENU = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: *mut c_void,
    pub hbrBackground: *mut c_void,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
#[derive(Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct GUID {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUERYENDSESSION: u32 = 0x0011;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x01;
pub const NIF_ICON: u32 = 0x02;
pub const NIF_TIP: u32 = 0x04;
pub const MF_STRING: u32 = 0x0000;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const SM_CXSMICON: i32 = 49;
pub const MB_ICONINFORMATION: u32 = 0x40;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

// ---------- registro (iniciar com o Windows) ----------

/// HKEY_CURRENT_USER: o valor 0x80000001 estendido com sinal, como no SDK.
pub const HKEY_CURRENT_USER: *mut c_void = 0x8000_0001u32 as i32 as isize as *mut c_void;
pub const REG_SZ: u32 = 1;
pub const RRF_RT_REG_SZ: u32 = 0x0000_0002;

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
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, callback: TIMERPROC) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn RegisterClassExW(classe: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        estilo_ex: u32,
        classe: *const u16,
        titulo: *const u16,
        estilo: u32,
        x: i32,
        y: i32,
        largura: i32,
        altura: i32,
        pai: HWND,
        menu: HMENU,
        instancia: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn PostQuitMessage(codigo: i32);
    pub fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> BOOL;
    pub fn FindWindowW(classe: *const u16, titulo: *const u16) -> HWND;
    pub fn RegisterWindowMessageW(nome: *const u16) -> u32;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, texto: *const u16) -> BOOL;
    pub fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reservado: i32, hwnd: HWND, rect: *const RECT) -> BOOL;
    pub fn DestroyMenu(menu: HMENU) -> BOOL;
    pub fn GetCursorPos(ponto: *mut POINT) -> BOOL;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn CreateIconIndirect(info: *const ICONINFO) -> HICON;
    pub fn GetSystemMetrics(indice: i32) -> i32;
    pub fn MessageBoxW(hwnd: HWND, texto: *const u16, titulo: *const u16, tipo: u32) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn Shell_NotifyIconW(acao: u32, dados: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegSetKeyValueW(chave: *mut c_void, subchave: *const u16, valor: *const u16, tipo: u32, dados: *const c_void, tamanho: u32) -> i32;
    pub fn RegDeleteKeyValueW(chave: *mut c_void, subchave: *const u16, valor: *const u16) -> i32;
    pub fn RegGetValueW(
        chave: *mut c_void,
        subchave: *const u16,
        valor: *const u16,
        flags: u32,
        tipo: *mut u32,
        dados: *mut c_void,
        tamanho: *mut u32,
    ) -> i32;
}

/// Converte texto para UTF-16 terminado em zero (o formato da API "W").
pub fn texto_w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> HRGN;
    pub fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> HRGN;
    pub fn CombineRgn(destino: HRGN, a: HRGN, b: HRGN, modo: i32) -> i32;
    pub fn DeleteObject(obj: *mut c_void) -> BOOL;
    pub fn CreateBitmap(largura: i32, altura: i32, planos: u32, bits_por_pixel: u32, dados: *const c_void) -> HBITMAP;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn SetConsoleCtrlHandler(handler: PHANDLER_ROUTINE, add: BOOL) -> BOOL;
    pub fn GetModuleHandleW(nome: *const u16) -> HINSTANCE;
    pub fn CreateMutexW(atributos: *mut c_void, dono: BOOL, nome: *const u16) -> *mut c_void;
    pub fn GetLastError() -> u32;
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
