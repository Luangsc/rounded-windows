//! Tudo o que conversa com as janelas do Windows: listar, decidir se
//! arredonda, arredondar e restaurar.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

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

/// Proteção para jogos: tipos (classes) de janela de jogos e motores de
/// jogo. Janelas assim nunca são tocadas, nem em modo janela, para não
/// chamar atenção de anti-cheats. Reconhecemos pelo tipo da janela porque
/// isso não exige abrir o processo do jogo (o que anti-cheats vigiam).
const CLASSES_JOGOS: &[&str] = &[
    "RiotWindowClass",            // League of Legends (partida)
    "UnrealWindow",               // Unreal Engine: Valorant, Fortnite, ...
    "LaunchUnrealUWindowsClient", // Unreal Engine 3: Rocket League, ...
    "UnityWndClass",              // Unity: Genshin, Hollow Knight, ...
    "Valve001",                   // Source: CS:GO antigo, TF2, ...
    "SDL_app",                    // SDL: CS2, Dota 2, ...
    "GLFW30",                     // GLFW: Minecraft Java, ...
    "Respawn001",                 // Apex Legends
    "TankWindowClass",            // Overwatch
    "grcWindow",                  // GTA V, Red Dead Redemption 2
    "CryENGINE",                  // CryEngine
    "WINDOWSCLIENT",              // Roblox
];

/// É janela de jogo? Primeira coisa conferida: se for, não fazemos mais
/// nenhuma chamada sobre ela.
fn eh_jogo(hwnd: HWND) -> bool {
    CLASSES_JOGOS.contains(&classe(hwnd).as_str())
}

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
    if eh_jogo(hwnd) {
        return false;
    }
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


/// Configuração escolhida pelo usuário.
#[derive(Clone, Copy)]
pub struct Config {
    pub raio: i32,
    pub cantos: Cantos,
}

/// Configuração do programa, definida uma vez no início (pelo `main`).
pub static CONFIG: OnceLock<Config> = OnceLock::new();

/// Bordas invisíveis de cada janela (distância da janela até a parte
/// visível). Medidas uma vez, com a janela normal e a sombra ligada, e
/// guardadas até a janela fechar: depois de desligar a sombra o Windows não
/// informa mais, e durante animações (abrir, voltar do minimizado) informa
/// valores errados.
static MARGENS: Mutex<Vec<(usize, RECT)>> = Mutex::new(Vec::new());

/// Janelas arredondadas por esta execução (para restaurar ao sair).
static ARREDONDADAS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Janelas cujas bordas ainda não puderam ser medidas direito.
/// Guarda (janela, tentativas já feitas); o timer tenta de novo.
static PENDENTES: Mutex<Vec<(usize, u8)>> = Mutex::new(Vec::new());
static TIMER_ATIVO: AtomicBool = AtomicBool::new(false);
const MAX_TENTATIVAS: u8 = 5;
const ESPERA_MS: u32 = 200;

/// Proteção contra "cabo de guerra": alguns apps (ex.: Spotify) desfazem o
/// recorte sozinhos; refazer sem parar trava o programa. Guardamos quantas
/// vezes refizemos o recorte de cada janela num intervalo curto.
static REFEITOS: Mutex<Vec<(usize, Instant, u32)>> = Mutex::new(Vec::new());
/// Janelas em que desistimos nesta execução (o app não aceita o recorte).
static DESISTIDAS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
const MAX_REFEITOS: u32 = 5;
const INTERVALO_REFEITOS: Duration = Duration::from_secs(2);

/// Registra que vamos refazer o recorte; `true` = já passou do limite.
fn passou_do_limite(hwnd: HWND) -> bool {
    let agora = Instant::now();
    let mut lista = travar(&REFEITOS);
    match lista.iter_mut().find(|e| e.0 == hwnd as usize) {
        Some(e) if agora.duration_since(e.1) < INTERVALO_REFEITOS => {
            e.2 += 1;
            e.2 > MAX_REFEITOS
        }
        Some(e) => {
            e.1 = agora;
            e.2 = 1;
            false
        }
        None => {
            lista.push((hwnd as usize, agora, 1));
            false
        }
    }
}

fn desistida(hwnd: HWND) -> bool {
    travar(&DESISTIDAS).contains(&(hwnd as usize))
}

/// Escreve no console sem travar se ele já tiver sido fechado.
pub fn escrever(texto: std::fmt::Arguments) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{texto}");
}

/// Trava um Mutex mesmo que outra thread tenha dado pânico com ele.
fn travar<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn debug() -> bool {
    std::env::var_os("RW_DEBUG").is_some()
}

fn definir_sombra(hwnd: HWND, ligada: bool) -> HRESULT {
    let politica = if ligada { DWMNCRP_USEWINDOWSTYLE } else { DWMNCRP_DISABLED };
    // SAFETY: ponteiro para um u32 local, com o tamanho certo.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            &politica as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        )
    }
}

// ---------- tentar de novo depois (timer) ----------

fn tentativas(hwnd: HWND) -> u8 {
    travar(&PENDENTES).iter().find(|p| p.0 == hwnd as usize).map_or(0, |p| p.1)
}

/// Marca a janela para tentar de novo e liga o timer, se preciso.
fn agendar(hwnd: HWND) {
    {
        let mut lista = travar(&PENDENTES);
        match lista.iter_mut().find(|p| p.0 == hwnd as usize) {
            Some(p) => p.1 += 1,
            None => lista.push((hwnd as usize, 1)),
        }
    }
    if !TIMER_ATIVO.swap(true, Ordering::SeqCst) {
        // SAFETY: timer da thread atual (chega pelo laço de mensagens).
        unsafe { SetTimer(null_mut(), 0, ESPERA_MS, ao_timer) };
    }
}

unsafe extern "system" fn ao_timer(_hwnd: HWND, _msg: u32, id: usize, _tempo: u32) {
    // SAFETY: desliga este mesmo timer (usamos como disparo único).
    unsafe { KillTimer(null_mut(), id) };
    TIMER_ATIVO.store(false, Ordering::SeqCst);
    let Some(&cfg) = CONFIG.get() else { return };
    let lista: Vec<usize> = travar(&PENDENTES).iter().map(|p| p.0).collect();
    for h in lista {
        let hwnd = h as HWND;
        // SAFETY: só verifica se a janela ainda existe.
        let existe = unsafe { IsWindow(hwnd) } != 0;
        if !existe || atualizar(hwnd, cfg).is_none() {
            travar(&PENDENTES).retain(|p| p.0 != h);
        }
    }
}

// ---------- medir as bordas ----------

/// As bordas medidas fazem sentido? Numa janela redimensionável, a borda
/// invisível costuma ser igual dos lados e embaixo (ex.: 7, 0, 7, 7).
/// Valores diferentes ou tudo zero indicam que o Windows ainda está
/// preparando a janela.
fn margens_validas(hwnd: HWND, m: &RECT) -> bool {
    let dentro_do_normal = |v: i32| (0..=32).contains(&v);
    if ![m.left, m.top, m.right, m.bottom].into_iter().all(dentro_do_normal) {
        return false;
    }
    // SAFETY: só leitura do estilo.
    let estilo = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    if estilo & WS_THICKFRAME == 0 {
        return true;
    }
    m.left == m.right && m.bottom == m.left && m.left != 0
}

/// Bordas da janela: as guardadas ou, se não houver, mede agora.
/// `None` = ainda não deu para medir direito (vai tentar de novo).
fn margens(hwnd: HWND, janela: &RECT) -> Option<RECT> {
    if let Some(&(_, m)) = travar(&MARGENS).iter().find(|e| e.0 == hwnd as usize) {
        return Some(m);
    }
    if eh_nossa(hwnd) {
        // Sobra de uma execução anterior: religa a sombra e tira o recorte
        // para medir do jeito certo.
        definir_sombra(hwnd, true);
        // SAFETY: região nula = sem recorte.
        unsafe { SetWindowRgn(hwnd, null_mut(), 0) };
    }
    let v = moldura_visivel(hwnd, janela);
    let m = RECT {
        left: v.left - janela.left,
        top: v.top - janela.top,
        right: janela.right - v.right,
        bottom: janela.bottom - v.bottom,
    };
    let feitas = tentativas(hwnd);
    if debug() {
        diga!("    [debug] bordas medidas: esq {} topo {} dir {} base {} (tentativa {feitas})", m.left, m.top, m.right, m.bottom);
    }
    if !margens_validas(hwnd, &m) && feitas < MAX_TENTATIVAS {
        agendar(hwnd);
        return None;
    }
    // Depois de algumas tentativas, aceita como veio (alguns apps têm
    // bordas diferentes de verdade, ex.: sem borda invisível).
    travar(&PENDENTES).retain(|p| p.0 != hwnd as usize);
    travar(&MARGENS).push((hwnd as usize, m));
    Some(m)
}

// ---------- arredondar / restaurar ----------

/// Decide o que fazer com a janela agora: arredondar, refazer o recorte
/// (mudou de tamanho ou alguém trocou o recorte) ou restaurar (ex.: foi
/// maximizada). `Some(resultado)` se tentou arredondar; `None` se não devia.
pub fn atualizar(hwnd: HWND, cfg: Config) -> Option<Result<bool, &'static str>> {
    // Jogo vem primeiro: nem a etiqueta é consultada numa janela de jogo.
    if eh_jogo(hwnd) || !ativo() || desistida(hwnd) {
        return None;
    }
    if deve_arredondar(hwnd) {
        Some(arredondar(hwnd, cfg))
    } else {
        if eh_nossa(hwnd) {
            restaurar(hwnd);
        }
        None
    }
}

/// Recorta a janela com cantos arredondados.
/// `Ok(true)` = recortou agora; `Ok(false)` = já estava certo (ou vai
/// tentar de novo daqui a pouco).
pub fn arredondar(hwnd: HWND, cfg: Config) -> Result<bool, &'static str> {
    // SAFETY: chamadas Win32 com ponteiros válidos; a região passa a
    // pertencer ao Windows se SetWindowRgn der certo, senão apagamos.
    unsafe {
        let mut janela: RECT = zeroed();
        if GetWindowRect(hwnd, &mut janela) == 0 {
            return Err("não consegui ler o tamanho da janela");
        }
        let largura = janela.right - janela.left;
        let altura = janela.bottom - janela.top;
        let Some(m) = margens(hwnd, &janela) else {
            return Ok(false);
        };

        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let diametro = 2 * cfg.raio * dpi / 96;
        // O Windows 10 desenha uma borda reta de 1 px em volta da janela.
        // Com o canto arredondado ela fica "sobrando" nas laterais, então
        // recortamos 1 px (ajustado ao DPI) para dentro e a escondemos.
        let borda = (dpi / 96).max(1);

        // A região usa coordenadas relativas ao canto da janela.
        let esquerda = m.left + borda;
        let topo = m.top + borda;
        let direita = largura - m.right - borda;
        let base = altura - m.bottom - borda;

        // Já está com o nosso recorte, do tamanho certo? (Também pega o caso
        // de o tema do Windows ter trocado o recorte por um quadrado.)
        let ja_nossa = eh_nossa(hwnd);
        let mut caixa: RECT = zeroed();
        if ja_nossa
            && GetWindowRgnBox(hwnd, &mut caixa) != RGN_ERROR
            && (caixa.left, caixa.top, caixa.right, caixa.bottom) == (esquerda, topo, direita, base)
        {
            return Ok(false);
        }
        if ja_nossa {
            if debug() {
                escrever(format_args!(
                    "    [debug] refazendo recorte: atual {},{} até {},{} | esperado {esquerda},{topo} até {direita},{base}",
                    caixa.left, caixa.top, caixa.right, caixa.bottom
                ));
            }
            if passou_do_limite(hwnd) {
                restaurar(hwnd);
                travar(&DESISTIDAS).push(hwnd as usize);
                return Err("o app desfaz o recorte sozinho; desisti desta janela");
            }
        }

        // Só os cantos de cima: estica o retângulo arredondado para baixo e
        // depois corta reto na base visível (sem invadir a borda invisível
        // de redimensionar, que aparece como uma faixa clara).
        let base_arredondada = match cfg.cantos {
            Cantos::Superiores => base + diametro,
            Cantos::Todos => base,
        };

        // O DWM continua desenhando sombra e borda no formato quadrado antigo,
        // e elas aparecem como um "fantasma" fora da curva. Desligamos ANTES
        // de recortar (as bordas já foram medidas, com a sombra ligada).
        if !ja_nossa {
            let hr = definir_sombra(hwnd, false);
            if debug() {
                diga!("    [debug] desligar sombra: HRESULT 0x{:08X}", hr as u32);
            }
        }

        // (+1: CreateRoundRectRgn deixa de fora a última linha/coluna.)
        let regiao = CreateRoundRectRgn(esquerda, topo, direita + 1, base_arredondada + 1, diametro, diametro);
        if regiao.is_null() {
            return Err("não consegui criar a região");
        }
        if cfg.cantos == Cantos::Superiores {
            let corte = CreateRectRgn(esquerda, topo, direita, base);
            if !corte.is_null() {
                CombineRgn(regiao, regiao, corte, RGN_AND);
                DeleteObject(corte);
            }
        }
        if SetWindowRgn(hwnd, regiao, 1) == 0 {
            DeleteObject(regiao);
            if !ja_nossa {
                definir_sombra(hwnd, true);
            }
            return Err("o Windows recusou (app rodando como administrador?)");
        }
        SetPropW(hwnd, etiqueta().as_ptr(), 1 as *mut c_void);
        let mut lista = travar(&ARREDONDADAS);
        if !lista.contains(&(hwnd as usize)) {
            lista.push(hwnd as usize);
        }
    }
    Ok(true)
}

/// Devolve a janela ao formato original (recorte e sombra).
pub fn restaurar(hwnd: HWND) {
    travar(&ARREDONDADAS).retain(|&h| h != hwnd as usize);
    // SAFETY: região nula = remover o recorte.
    unsafe {
        if IsWindow(hwnd) != 0 {
            SetWindowRgn(hwnd, null_mut(), 1);
            definir_sombra(hwnd, true);
            RemovePropW(hwnd, etiqueta().as_ptr());
        }
    }
}

/// A janela foi fechada: só esquecemos dela (não há o que restaurar).
pub fn esquecer(hwnd: HWND) {
    let h = hwnd as usize;
    travar(&ARREDONDADAS).retain(|&x| x != h);
    travar(&MARGENS).retain(|e| e.0 != h);
    travar(&PENDENTES).retain(|p| p.0 != h);
    travar(&REFEITOS).retain(|e| e.0 != h);
    travar(&DESISTIDAS).retain(|&x| x != h);
}

// ---------- ligar / desligar ----------

/// O programa está arredondando? (O menu da bandeja liga e desliga.)
static ATIVO: AtomicBool = AtomicBool::new(false);

pub fn ativo() -> bool {
    ATIVO.load(Ordering::SeqCst)
}

/// Liga e arredonda as janelas que já estão abertas.
pub fn ligar() {
    ATIVO.store(true, Ordering::SeqCst);
    let Some(&cfg) = CONFIG.get() else { return };
    let (mut ok, mut aguardando, mut falhas, mut ignoradas) = (0, 0, 0, 0);
    for hwnd in listar() {
        match atualizar(hwnd, cfg) {
            None => ignoradas += 1,
            Some(Ok(true)) => {
                ok += 1;
                escrever(format_args!("  arredondada: {}", titulo(hwnd)));
            }
            // Bordas ainda não medidas direito; o timer tenta de novo.
            Some(Ok(false)) => {
                aguardando += 1;
                escrever(format_args!("  aguardando:  {}", titulo(hwnd)));
            }
            Some(Err(motivo)) => {
                falhas += 1;
                escrever(format_args!("  FALHOU:      {} ({motivo})", titulo(hwnd)));
            }
        }
    }
    escrever(format_args!(
        "\n{ok} arredondadas, {aguardando} aguardando, {falhas} falharam, {ignoradas} ignoradas (menus, ocultas, maximizadas...)."
    ));
}

/// Desliga e devolve todas as janelas ao normal. Retorna quantas.
pub fn desligar() -> usize {
    ATIVO.store(false, Ordering::SeqCst);
    travar(&PENDENTES).clear();
    restaurar_todas()
}

/// Restaura todas as janelas arredondadas por esta execução.
pub fn restaurar_todas() -> usize {
    let lista: Vec<usize> = travar(&ARREDONDADAS).clone();
    for &hwnd in &lista {
        restaurar(hwnd as HWND);
    }
    lista.len()
}
