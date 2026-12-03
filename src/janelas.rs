//! Tudo o que conversa com as janelas do Windows: listar, decidir se
//! arredonda, arredondar e restaurar.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use crate::win32::*;

/// Raio do canto em pixels a 100% de escala (escolhido nos testes visuais;
/// o Windows 11 usa 8).
pub const RAIO_PADRAO: i32 = 14;

/// Quais cantos arredondar.
#[derive(Clone, Copy, PartialEq)]
pub enum Cantos {
    /// Só os dois de cima (padrão).
    Superiores,
    /// Os quatro.
    Todos,
}

/// Janelas do próprio Windows que nunca devem ser recortadas.
const CLASSES_IGNORADAS: &[&str] = &[
    "Shell_TrayWnd",          // barra de tarefas
    "Shell_SecondaryTrayWnd", // barra de tarefas do 2º monitor
    "Progman",                // área de trabalho
    "WorkerW",                // área de trabalho (papel de parede)
];

/// Nome da "etiqueta" que colocamos nas janelas que arredondamos.
/// Ela fica na janela mesmo se o nosso programa fechar de repente, então
/// sabemos depois que aquele recorte é nosso (e não do próprio app).
fn etiqueta() -> Vec<u16> {
    "RoundedWindows.Arredondada\0".encode_utf16().collect()
}

/// Esta janela foi arredondada por nós (agora ou numa execução anterior)?
pub fn eh_nossa(hwnd: HWND) -> bool {
    // SAFETY: nome terminado em zero; só leitura.
    unsafe { !GetPropW(hwnd, etiqueta().as_ptr()).is_null() }
}

/// Lista todas as janelas de nível superior (as "janelas principais").
pub fn listar() -> Vec<HWND> {
    unsafe extern "system" fn coletar(hwnd: HWND, lista: LPARAM) -> BOOL {
        // SAFETY: `lista` é o ponteiro para o Vec passado logo abaixo.
        let lista = unsafe { &mut *(lista as *mut Vec<HWND>) };
        lista.push(hwnd);
        1 // continuar
    }
    let mut lista: Vec<HWND> = Vec::new();
    // SAFETY: o Vec vive até o fim da chamada, que é síncrona.
    unsafe { EnumWindows(coletar, &mut lista as *mut _ as LPARAM) };
    lista
}

pub fn titulo(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: buffer válido com o tamanho informado.
    let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn classe(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: buffer válido com o tamanho informado.
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// Retângulo visível da janela. No Windows 10, `GetWindowRect` inclui uma
/// borda invisível de ~7 px usada para redimensionar; o DWM informa o
/// retângulo realmente desenhado.
fn moldura_visivel(hwnd: HWND, janela: &RECT) -> RECT {
    // SAFETY: RECT é só números; o ponteiro e o tamanho batem.
    unsafe {
        let mut moldura: RECT = zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut moldura as *mut _ as *mut c_void,
            size_of::<RECT>() as u32,
        );
        if hr < 0 { *janela } else { moldura }
    }
}

/// Janela ocupa o monitor inteiro (jogo, vídeo em tela cheia)?
fn tela_cheia(hwnd: HWND, janela: &RECT) -> bool {
    // SAFETY: MONITORINFO com cbSize preenchido, como a API exige.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
        let m = info.rcMonitor;
        janela.left <= m.left && janela.top <= m.top && janela.right >= m.right && janela.bottom >= m.bottom
    }
}

/// Regras do PRD para decidir se uma janela é "normal".
pub fn deve_arredondar(hwnd: HWND) -> bool {
    // SAFETY: só leitura de propriedades da janela.
    unsafe {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
            return false;
        }
        let estilo = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let estilo_ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if estilo & WS_CHILD != 0 || estilo_ex & WS_EX_TOOLWINDOW != 0 {
            return false;
        }
        let tem_moldura = estilo & WS_CAPTION == WS_CAPTION || estilo & WS_THICKFRAME != 0;
        if !tem_moldura {
            return false;
        }
        // Janelas "escondidas" pelo DWM (ex.: apps UWP suspensos).
        let mut escondida: u32 = 0;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut escondida as *mut _ as *mut c_void,
            size_of::<u32>() as u32,
        );
        if escondida != 0 {
            return false;
        }
        // Se o app já usa uma forma própria, não mexemos nela
        // (a não ser que a forma seja nossa, de uma execução anterior).
        let mut caixa: RECT = zeroed();
        if GetWindowRgnBox(hwnd, &mut caixa) != RGN_ERROR && !eh_nossa(hwnd) {
            return false;
        }
        let mut janela: RECT = zeroed();
        if GetWindowRect(hwnd, &mut janela) == 0 || tela_cheia(hwnd, &janela) {
            return false;
        }
    }
    !CLASSES_IGNORADAS.contains(&classe(hwnd).as_str())
}

/// Recorta a janela com cantos arredondados.
pub fn arredondar(hwnd: HWND, raio: i32, cantos: Cantos) -> Result<(), &'static str> {
    // SAFETY: chamadas Win32 com ponteiros válidos; a região passa a
    // pertencer ao Windows se SetWindowRgn der certo, senão apagamos.
    unsafe {
        let mut janela: RECT = zeroed();
        if GetWindowRect(hwnd, &mut janela) == 0 {
            return Err("não consegui ler o tamanho da janela");
        }
        let moldura = moldura_visivel(hwnd, &janela);
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let diametro = 2 * raio * dpi / 96;

        // O Windows 10 desenha uma borda reta de 1 px em volta da janela.
        // Com o canto arredondado ela fica "sobrando" nas laterais, então
        // recortamos 1 px (ajustado ao DPI) para dentro e a escondemos.
        let borda = (dpi / 96).max(1);

        // A região usa coordenadas relativas ao canto da janela.
        let esquerda = moldura.left - janela.left + borda;
        let topo = moldura.top - janela.top + borda;
        let direita = moldura.right - janela.left - borda;
        let base = moldura.bottom - janela.top - borda;
        // Só os cantos de cima: estica o retângulo arredondado para baixo e
        // depois corta reto na base visível (sem invadir a borda invisível
        // de redimensionar, que aparece como uma faixa clara).
        let base_arredondada = match cantos {
            Cantos::Superiores => base + diametro,
            Cantos::Todos => base,
        };

        // O DWM continua desenhando sombra e borda no formato quadrado antigo,
        // e elas aparecem como um "fantasma" fora da curva. Desligamos ANTES
        // de recortar (a moldura já foi medida acima, com a sombra ligada).
        let politica = DWMNCRP_DISABLED;
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            &politica as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
        if std::env::var_os("RW_DEBUG").is_some() {
            println!("    [debug] desligar sombra: HRESULT 0x{:08X}", hr as u32);
        }

        // (+1: CreateRoundRectRgn deixa de fora a última linha/coluna.)
        let regiao = CreateRoundRectRgn(esquerda, topo, direita + 1, base_arredondada + 1, diametro, diametro);
        if regiao.is_null() {
            return Err("não consegui criar a região");
        }
        if cantos == Cantos::Superiores {
            let corte = CreateRectRgn(esquerda, topo, direita, base);
            if !corte.is_null() {
                CombineRgn(regiao, regiao, corte, RGN_AND);
                DeleteObject(corte);
            }
        }
        if SetWindowRgn(hwnd, regiao, 1) == 0 {
            DeleteObject(regiao);
            return Err("o Windows recusou (app rodando como administrador?)");
        }
        SetPropW(hwnd, etiqueta().as_ptr(), 1 as *mut c_void);
    }
    Ok(())
}

/// Devolve a janela ao formato original.
pub fn restaurar(hwnd: HWND) {
    // SAFETY: região nula = remover o recorte.
    unsafe {
        if IsWindow(hwnd) != 0 {
            SetWindowRgn(hwnd, null_mut(), 1);
            let politica = DWMNCRP_USEWINDOWSTYLE;
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_NCRENDERING_POLICY,
                &politica as *const u32 as *const c_void,
                size_of::<u32>() as u32,
            );
            RemovePropW(hwnd, etiqueta().as_ptr());
        }
    }
}
