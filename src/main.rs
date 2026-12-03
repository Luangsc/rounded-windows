//! Rounded Windows: cantos arredondados (estilo Windows 11) no Windows 10.
//!
//! Roda em segundo plano com um ícone na bandeja. Arredonda as janelas
//! abertas e acompanha as novas (abrir, redimensionar, maximizar,
//! minimizar). Sair pelo menu do ícone (ou `rounded-windows.exe --sair`)
//! devolve todas as janelas ao normal.

// Na versão final (release) não abre janela de terminal. Na versão de
// desenvolvimento (`cargo run`) o terminal continua, para ver as mensagens.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Igual ao `println!`, mas não derruba o programa se não houver console
/// (o `println!` entra em pânico nesse caso).
macro_rules! diga {
    ($($t:tt)*) => { $crate::janelas::escrever(format_args!($($t)*)) };
}

mod bandeja;
mod inicio;
mod janelas;
mod win32;

use std::ptr::{null, null_mut};

use janelas::{CONFIG, Cantos, Config};
use win32::*;

fn debug() -> bool {
    std::env::var_os("RW_DEBUG").is_some()
}

/// Ctrl+C ou fechar o terminal (só existe na versão de desenvolvimento).
unsafe extern "system" fn ao_fechar_console(_tipo: u32) -> BOOL {
    janelas::desligar();
    0 // deixa o Windows seguir e encerrar o programa
}

/// Chamado pelo Windows a cada evento de janela (abriu, mudou, fechou...).
unsafe extern "system" fn ao_evento(
    _hook: *mut std::ffi::c_void,
    evento: u32,
    hwnd: HWND,
    objeto: i32,
    filho: i32,
    _thread: u32,
    _tempo: u32,
) {
    // Só interessa a janela em si (não botões, cursor, etc.).
    if hwnd.is_null() || objeto != OBJID_WINDOW || filho != CHILDID_SELF {
        return;
    }
    // Só janelas principais.
    // SAFETY: só leitura.
    if unsafe { GetAncestor(hwnd, GA_ROOT) } != hwnd {
        return;
    }
    if evento == EVENT_OBJECT_DESTROY {
        janelas::esquecer(hwnd);
        return;
    }
    let Some(&cfg) = CONFIG.get() else { return };
    match janelas::atualizar(hwnd, cfg) {
        Some(Ok(true)) if debug() => diga!("  [evento 0x{evento:04X}] arredondada: {}", janelas::titulo(hwnd)),
        Some(Err(motivo)) if debug() => diga!("  [evento 0x{evento:04X}] FALHOU: {} ({motivo})", janelas::titulo(hwnd)),
        _ => {}
    }
}

fn ler_config() -> Config {
    // Opções pelo comando: `rounded-windows.exe 12 --todos`.
    let mut cfg = Config { raio: janelas::RAIO_PADRAO, cantos: Cantos::Superiores };
    for texto in std::env::args().skip(1) {
        match texto.as_str() {
            "--todos" => cfg.cantos = Cantos::Todos,
            "--sair" => {}
            _ => match texto.parse::<i32>() {
                Ok(r) if (1..=50).contains(&r) => cfg.raio = r,
                _ => diga!("Opção inválida \"{texto}\". Use um raio de 1 a 50, --todos ou --sair."),
            },
        }
    }
    cfg
}

/// `--sair`: pede para a cópia que está rodando fechar (ela restaura tudo).
fn pedir_para_sair() {
    // SAFETY: procura a janela escondida pela classe e manda "fechar".
    unsafe {
        let janela = FindWindowW(texto_w(bandeja::CLASSE).as_ptr(), null());
        if janela.is_null() {
            diga!("O Rounded Windows não está rodando.");
        } else {
            PostMessageW(janela, WM_CLOSE, 0, 0);
            diga!("Pedido para sair enviado.");
        }
    }
}

fn avisar(texto: &str) {
    // SAFETY: textos terminados em zero.
    unsafe {
        MessageBoxW(null_mut(), texto_w(texto).as_ptr(), texto_w("Rounded Windows").as_ptr(), MB_ICONINFORMATION);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--sair") {
        pedir_para_sair();
        return;
    }

    // Uma cópia só: duas brigariam pelas mesmas janelas.
    // SAFETY: o nome é texto terminado em zero; o "mutex" vive até o fim.
    let ja_rodando = unsafe {
        CreateMutexW(null_mut(), 0, texto_w("RoundedWindows.Instancia").as_ptr());
        GetLastError() == ERROR_ALREADY_EXISTS
    };
    if ja_rodando {
        avisar("O Rounded Windows já está rodando.\nProcure o ícone perto do relógio.");
        return;
    }

    // SAFETY: configurações do próprio processo, antes de qualquer janela.
    unsafe {
        // Sem isso, em telas com escala (125%, 150%...) o Windows nos daria
        // tamanhos "falsos" e o recorte sairia no lugar errado.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SetConsoleCtrlHandler(ao_fechar_console, 1);
    }

    let cfg = ler_config();
    let _ = CONFIG.set(cfg);
    let quais = match cfg.cantos {
        Cantos::Superiores => "só os de cima",
        Cantos::Todos => "os quatro",
    };
    diga!("Raio: {} px (a 100% de escala), cantos: {quais}\n", cfg.raio);

    let janela_bandeja = match bandeja::criar() {
        Ok(h) => h,
        Err(motivo) => {
            avisar(&format!("Não consegui criar o ícone na bandeja ({motivo})."));
            return;
        }
    };

    // 1) Janelas que já estão abertas.
    janelas::ligar();
    bandeja::atualizar(janela_bandeja);

    // 2) Daqui pra frente: avisos do Windows (de "janela fechou" até
    //    "janela mudou de lugar/tamanho").
    // SAFETY: callback com a assinatura que a API espera.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_LOCATIONCHANGE,
            null_mut(),
            ao_evento,
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if hook.is_null() {
        diga!("Não consegui acompanhar janelas novas; só as atuais foram arredondadas.");
    }
    diga!("Rodando. Para sair: menu do ícone na bandeja, ou rounded-windows.exe --sair");

    // 3) Laço de mensagens: por aqui chegam os avisos do Windows e os
    //    cliques no ícone. Termina quando a janela da bandeja é fechada.
    // SAFETY: MSG local, usado só nestas chamadas.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    if !hook.is_null() {
        // SAFETY: hook criado acima.
        unsafe { UnhookWinEvent(hook) };
    }
    let total = janelas::desligar();
    diga!("{total} janelas restauradas.");
}
