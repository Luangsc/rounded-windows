//! Ícone na bandeja (perto do relógio) e o menu de clique.
//!
//! O Windows avisa os cliques no ícone mandando mensagens para uma janela.
//! Por isso criamos uma janela escondida (nunca aparece na tela) só para
//! receber esses avisos.

use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::{inicio, janelas, win32::*};

/// Nome da classe da janela escondida. O `--sair` procura por ele.
pub const CLASSE: &str = "RoundedWindows.Bandeja";
const TITULO: &str = "Rounded Windows";

/// Mensagem que o Windows manda quando o usuário clica no ícone.
const WM_BANDEJA: u32 = WM_APP + 1;
const ID_ICONE: u32 = 1;

const CMD_ARREDONDAR: usize = 1;
const CMD_INICIAR: usize = 2;
const CMD_SAIR: usize = 3;

/// Quando o Explorer reinicia (ou trava), a bandeja é recriada vazia e
/// avisa todo mundo com esta mensagem; aí colocamos o ícone de volta.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Os dois ícones (ligado/desligado), desenhados uma vez.
static ICONES: OnceLock<(usize, usize)> = OnceLock::new();

/// Cria a janela escondida e coloca o ícone na bandeja.
pub fn criar() -> Result<HWND, &'static str> {
    let classe = texto_w(CLASSE);
    let titulo = texto_w(TITULO);
    // SAFETY: estruturas preenchidas como a API exige; textos terminados em zero.
    unsafe {
        let instancia = GetModuleHandleW(null());
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: ao_mensagem,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instancia,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: classe.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&wc) == 0 {
            return Err("não consegui registrar a janela da bandeja");
        }
        let hwnd = CreateWindowExW(
            0, classe.as_ptr(), titulo.as_ptr(), 0, 0, 0, 0, 0,
            null_mut(), null_mut(), instancia, null_mut(),
        );
        if hwnd.is_null() {
            return Err("não consegui criar a janela da bandeja");
        }
        TASKBAR_CREATED.store(RegisterWindowMessageW(texto_w("TaskbarCreated").as_ptr()), Ordering::SeqCst);
        ICONES.get_or_init(|| (desenhar_icone(true) as usize, desenhar_icone(false) as usize));
        mexer_no_icone(hwnd, NIM_ADD);
        Ok(hwnd)
    }
}

/// Atualiza o ícone e o texto (ligado/desligado).
pub fn atualizar(hwnd: HWND) {
    mexer_no_icone(hwnd, NIM_MODIFY);
}

fn mexer_no_icone(hwnd: HWND, acao: u32) {
    let ligado = janelas::ativo();
    // SAFETY: estrutura zerada e preenchida; o Windows só lê.
    unsafe {
        let mut d: NOTIFYICONDATAW = std::mem::zeroed();
        d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        d.hWnd = hwnd;
        d.uID = ID_ICONE;
        if acao != NIM_DELETE {
            d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            d.uCallbackMessage = WM_BANDEJA;
            let (ligado_ico, desligado_ico) = *ICONES.get().unwrap_or(&(0, 0));
            d.hIcon = (if ligado { ligado_ico } else { desligado_ico }) as HICON;
            let dica = if ligado { "Rounded Windows: ligado" } else { "Rounded Windows: desligado" };
            for (i, c) in dica.encode_utf16().take(d.szTip.len() - 1).enumerate() {
                d.szTip[i] = c;
            }
        }
        Shell_NotifyIconW(acao, &d);
    }
}

/// Recebe todas as mensagens da janela escondida.
unsafe extern "system" fn ao_mensagem(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    // SAFETY: chamadas Win32 com a própria janela.
    unsafe {
        match msg {
            WM_BANDEJA => {
                let clique = (lparam & 0xFFFF) as u32;
                if clique == WM_RBUTTONUP || clique == WM_LBUTTONUP {
                    mostrar_menu(hwnd);
                }
                0
            }
            // Desligando/saindo do Windows: devolve as janelas ao normal.
            WM_QUERYENDSESSION => 1,
            WM_ENDSESSION => {
                if wparam != 0 {
                    janelas::desligar();
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                mexer_no_icone(hwnd, NIM_DELETE);
                PostQuitMessage(0);
                0
            }
            m if m != 0 && m == TASKBAR_CREATED.load(Ordering::SeqCst) => {
                mexer_no_icone(hwnd, NIM_ADD);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn mostrar_menu(hwnd: HWND) {
    // SAFETY: menu criado e destruído aqui; textos terminados em zero.
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let item = |id: usize, texto: &str, marcado: bool| {
            let t = texto_w(texto);
            AppendMenuW(menu, MF_STRING | if marcado { MF_CHECKED } else { 0 }, id, t.as_ptr());
        };
        item(CMD_ARREDONDAR, "Arredondar janelas", janelas::ativo());
        item(CMD_INICIAR, "Iniciar com o Windows", inicio::ativado());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        item(CMD_SAIR, "Sair", false);

        let mut ponto = POINT::default();
        GetCursorPos(&mut ponto);
        // Sem isso o menu não fecha ao clicar fora (exigência do Windows).
        SetForegroundWindow(hwnd);
        let escolha = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            ponto.x,
            ponto.y,
            0,
            hwnd,
            null(),
        ) as usize;
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        match escolha {
            CMD_ARREDONDAR => {
                if janelas::ativo() {
                    janelas::desligar();
                } else {
                    janelas::ligar();
                }
                atualizar(hwnd);
            }
            CMD_INICIAR => {
                inicio::definir(!inicio::ativado());
            }
            CMD_SAIR => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

/// Desenha o ícone: uma "janela" com os cantos de cima arredondados.
/// Azul = ligado, cinza = desligado. Feito pixel a pixel para não precisar
/// de arquivo de imagem nem de ferramenta extra para embutir recursos.
fn desenhar_icone(ligado: bool) -> HICON {
    // SAFETY: só lê uma métrica do sistema.
    let t = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
    let (cor_titulo, cor_corpo): (u32, u32) =
        if ligado { (0x2563EB, 0xBFDBFE) } else { (0x6B7280, 0xE5E7EB) };

    let tf = t as f32;
    let margem = (tf / 8.0).max(1.0);
    let (esq, topo, dir, base) = (margem, margem + tf / 16.0, tf - margem, tf - margem);
    let raio = tf / 4.0;
    let faixa = topo + (tf / 4.0).max(3.0);

    // Ponto (x, y) está dentro da janelinha (cantos de cima arredondados)?
    let dentro = |x: f32, y: f32| {
        if x < esq || x >= dir || y < topo || y >= base {
            return false;
        }
        for cx in [esq + raio, dir - raio] {
            let cy = topo + raio;
            let no_canto = y < cy && ((cx < tf / 2.0 && x < cx) || (cx > tf / 2.0 && x > cx));
            if no_canto && (x - cx).powi(2) + (y - cy).powi(2) > raio * raio {
                return false;
            }
        }
        true
    };

    // 4x4 amostras por pixel: as bordas da curva ficam suaves.
    let mut pixels = vec![0u32; (t * t) as usize];
    for py in 0..t {
        for px in 0..t {
            let mut cobertura = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = px as f32 + (sx as f32 + 0.5) / 4.0;
                    let y = py as f32 + (sy as f32 + 0.5) / 4.0;
                    if dentro(x, y) {
                        cobertura += 1;
                    }
                }
            }
            if cobertura > 0 {
                let alfa = (cobertura * 255 / 16) as u32;
                let cor = if (py as f32 + 0.5) < faixa { cor_titulo } else { cor_corpo };
                pixels[(py * t + px) as usize] = (alfa << 24) | cor;
            }
        }
    }

    // Máscara de 1 bit (toda zero): com cor de 32 bits, quem manda é o alfa.
    let bytes_por_linha = ((t + 15) / 16 * 2) as usize;
    let mascara = vec![0u8; bytes_por_linha * t as usize];
    // SAFETY: buffers do tamanho certo; os bitmaps são apagados depois de
    // criar o ícone (o ícone guarda a própria cópia).
    unsafe {
        let cor = CreateBitmap(t, t, 1, 32, pixels.as_ptr().cast());
        let mask = CreateBitmap(t, t, 1, 1, mascara.as_ptr().cast());
        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: cor };
        let icone = CreateIconIndirect(&info);
        DeleteObject(cor);
        DeleteObject(mask);
        icone
    }
}
