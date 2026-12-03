//! Arredonda as janelas abertas e continua acompanhando: janelas novas,
//! redimensionadas, maximizadas ou minimizadas. Enter restaura tudo e sai.

/// Igual ao `println!`, mas não derruba o programa se o console já tiver
/// sido fechado (o `println!` entra em pânico nesse caso).
macro_rules! diga {
    ($($t:tt)*) => { $crate::janelas::escrever(format_args!($($t)*)) };
}

mod janelas;
mod win32;

use std::io::{self, BufRead};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use janelas::{CONFIG, Cantos, Config};
use win32::*;

/// Ligado quando o programa está saindo: para de arredondar janelas.
static ENCERRANDO: AtomicBool = AtomicBool::new(false);

fn debug() -> bool {
    std::env::var_os("RW_DEBUG").is_some()
}

/// Chamado pelo Windows quando o usuário aperta Ctrl+C ou fecha o console.
unsafe extern "system" fn ao_fechar(_tipo: u32) -> BOOL {
    ENCERRANDO.store(true, Ordering::SeqCst);
    janelas::restaurar_todas();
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
    if ENCERRANDO.load(Ordering::SeqCst) {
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
    let cfg = *CONFIG.get().expect("config definida no início");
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
        if texto == "--todos" {
            cfg.cantos = Cantos::Todos;
            continue;
        }
        match texto.parse::<i32>() {
            Ok(r) if (1..=50).contains(&r) => cfg.raio = r,
            _ => diga!("Opção inválida \"{texto}\". Use um raio de 1 a 50 e/ou --todos."),
        }
    }
    cfg
}

fn main() {
    // SAFETY: configurações do próprio processo, antes de qualquer janela.
    unsafe {
        // Sem isso, em telas com escala (125%, 150%...) o Windows nos daria
        // tamanhos "falsos" e o recorte sairia no lugar errado.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SetConsoleCtrlHandler(ao_fechar, 1);
    }

    let cfg = ler_config();
    let _ = CONFIG.set(cfg);
    let quais = match cfg.cantos {
        Cantos::Superiores => "só os de cima",
        Cantos::Todos => "os quatro",
    };
    diga!("Raio: {} px (a 100% de escala), cantos: {quais}\n", cfg.raio);

    // 1) Janelas que já estão abertas.
    let (mut ok, mut aguardando, mut falhas, mut ignoradas) = (0, 0, 0, 0);
    for hwnd in janelas::listar() {
        match janelas::atualizar(hwnd, cfg) {
            None => ignoradas += 1,
            Some(Ok(true)) => {
                ok += 1;
                diga!("  arredondada: {}", janelas::titulo(hwnd));
            }
            // Bordas ainda não medidas direito; o timer tenta de novo.
            Some(Ok(false)) => {
                aguardando += 1;
                diga!("  aguardando:  {}", janelas::titulo(hwnd));
            }
            Some(Err(motivo)) => {
                falhas += 1;
                diga!("  FALHOU:      {} ({motivo})", janelas::titulo(hwnd));
            }
        }
    }
    diga!(
        "\n{ok} arredondadas, {aguardando} aguardando, {falhas} falharam, {ignoradas} ignoradas (menus, ocultas, maximizadas...)."
    );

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
    diga!("Acompanhando janelas novas. Pressione Enter para restaurar tudo e sair.");

    // 3) O Enter é lido em outra thread; ela avisa o laço principal para parar.
    // SAFETY: só lê o id da thread atual.
    let thread_principal = unsafe { GetCurrentThreadId() };
    std::thread::spawn(move || {
        let _ = io::stdin().lock().read_line(&mut String::new());
        // SAFETY: mensagem simples para a thread principal.
        unsafe { PostThreadMessageW(thread_principal, WM_QUIT, 0, 0) };
    });

    // 4) Laço de mensagens: é por aqui que os avisos do Windows chegam.
    // SAFETY: MSG local, usado só nestas chamadas.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    ENCERRANDO.store(true, Ordering::SeqCst);
    if !hook.is_null() {
        // SAFETY: hook criado acima.
        unsafe { UnhookWinEvent(hook) };
    }
    let total = janelas::restaurar_todas();
    diga!("{total} janelas restauradas.");
}
