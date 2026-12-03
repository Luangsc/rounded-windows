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

    // Opções pelo comando: `rounded-windows.exe 12 --todos`.
    let mut raio = janelas::RAIO_PADRAO;
    let mut cantos = janelas::Cantos::Superiores;
    for texto in std::env::args().skip(1) {
        if texto == "--todos" {
            cantos = janelas::Cantos::Todos;
            continue;
        }
        match texto.parse::<i32>() {
            Ok(r) if (1..=50).contains(&r) => raio = r,
            _ => println!("Opção inválida \"{texto}\". Use um raio de 1 a 50 e/ou --todos."),
        }
    }
    let quais = match cantos {
        janelas::Cantos::Superiores => "só os de cima",
        janelas::Cantos::Todos => "os quatro",
    };
    println!("Raio: {raio} px (a 100% de escala), cantos: {quais}\n");

    let (mut ok, mut falhas, mut ignoradas) = (0, 0, 0);
    for hwnd in janelas::listar() {
        if !janelas::deve_arredondar(hwnd) {
            // Sobrou recorte nosso de uma execução que fechou sem restaurar
            // e agora a janela não deve ser arredondada (ex.: maximizada).
            if janelas::eh_nossa(hwnd) {
                janelas::restaurar(hwnd);
            }
            ignoradas += 1;
            continue;
        }
        let nome = janelas::titulo(hwnd);
        match janelas::arredondar(hwnd, raio, cantos) {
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
