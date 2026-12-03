//! MVP: arredonda as janelas já abertas, espera Enter e restaura tudo.

mod janelas;
mod win32;

use std::io::{self, BufRead};
use std::sync::Mutex;

use win32::{
    BOOL, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetConsoleCtrlHandler,
    SetProcessDpiAwarenessContext,
};

/// Janelas que nós arredondamos (guardadas como número para poder ser
/// usadas por outra thread, no aviso de Ctrl+C/fechar).
static ARREDONDADAS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn restaurar_todas() -> usize {
    let mut lista = ARREDONDADAS.lock().unwrap_or_else(|e| e.into_inner());
    let total = lista.len();
    for hwnd in lista.drain(..) {
        janelas::restaurar(hwnd as _);
    }
    total
}

/// Chamado pelo Windows quando o usuário aperta Ctrl+C ou fecha o console.
unsafe extern "system" fn ao_fechar(_tipo: u32) -> BOOL {
    restaurar_todas();
    0 // deixa o Windows seguir e encerrar o programa
}

fn main() {
    // SAFETY: configurações do próprio processo, antes de qualquer janela.
    unsafe {
        // Sem isso, em telas com escala (125%, 150%...) o Windows nos daria
        // tamanhos "falsos" e o recorte sairia no lugar errado.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SetConsoleCtrlHandler(ao_fechar, 1);
    }

    let (mut ok, mut falhas, mut ignoradas) = (0, 0, 0);
    for hwnd in janelas::listar() {
        if !janelas::deve_arredondar(hwnd) {
            ignoradas += 1;
            continue;
        }
        let nome = janelas::titulo(hwnd);
        match janelas::arredondar(hwnd, janelas::RAIO_PADRAO) {
            Ok(()) => {
                ok += 1;
                ARREDONDADAS.lock().unwrap().push(hwnd as usize);
                println!("  arredondada: {nome}");
            }
            Err(motivo) => {
                falhas += 1;
                println!("  FALHOU:      {nome} ({motivo})");
            }
        }
    }

    println!("\n{ok} arredondadas, {falhas} falharam, {ignoradas} ignoradas (menus, ocultas, maximizadas...).");
    println!("Pressione Enter para restaurar as janelas e sair.");
    let _ = io::stdin().lock().read_line(&mut String::new());

    let total = restaurar_todas();
    println!("{total} janelas restauradas.");
}
