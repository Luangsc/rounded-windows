# Decisões

Formato: data — decisão — motivo — alternativas descartadas.

## 2026-12-02 — Linguagem: Rust
**Motivo:** pedido de "mais leve e otimizado possível". Rust gera um .exe pequeno (centenas de KB), usa pouca RAM e não precisa de runtime instalado.
**Descartado:** Python (pesado, precisa de interpretador), C# (.NET usa dezenas de MB de RAM), C/C++ (mais fácil de errar com memória).

## 2026-12-02 — Toolchain GNU em vez de MSVC
**Motivo:** o alvo `x86_64-pc-windows-gnu` funciona sem instalar o Visual Studio Build Tools (vários GB).
**Descartado:** MSVC (download grande, sem ganho real para este projeto).

## 2026-12-02 — Recorte de região (`SetWindowRgn`) em vez de overlay
**Motivo:** fidelidade "bom o bastante" foi aceita. É simples, funciona na maioria dos apps e é fácil de desfazer.
**Custo aceito:** borda levemente serrilhada e sem sombra.
**Descartado:** janela-overlay desenhada por cima (visual idêntico ao Win11, mas muito mais complexo e frágil).

## 2026-12-02 — Eventos (`SetWinEventHook`) em vez de verificar periodicamente
**Motivo:** reage na hora em que uma janela abre/muda, e fica parado (0% CPU) o resto do tempo.
**Descartado:** loop verificando as janelas a cada X ms (gasta CPU à toa).

## 2026-12-02 — Ícone na bandeja
**Motivo:** permite ligar/desligar e sair facilmente, sem janela própria.

## 2026-12-02 — Escopo: todas as janelas normais, sem admin
**Motivo:** cobre o uso diário. Rodar como administrador fica como opção futura.

## 2026-12-02 — Sem dependências: API do Windows declarada à mão (`src/win32.rs`)
**Motivo:** o crate `windows-sys` exige a ferramenta `dlltool` (MinGW) no alvo GNU, que não vem com o Rust. Usamos só ~20 funções, então declaramos elas direto. `DwmGetWindowAttribute` é carregada em tempo de execução (`LoadLibraryW`), porque a `dwmapi` não tem biblioteca de importação no toolchain GNU.
**Descartado:** instalar MinGW só para ter o `dlltool`; trocar para o toolchain MSVC.

## 2026-12-02 — Usar a moldura visível (`DWMWA_EXTENDED_FRAME_BOUNDS`) para o recorte
**Motivo:** no Windows 10, `GetWindowRect` inclui uma borda invisível de ~7 px. Se o canto fosse arredondado nesse retângulo, a curva ficaria na parte invisível e nada mudaria na tela.

## 2026-12-02 — Não mexer em janelas que já têm região própria
**Motivo:** alguns apps usam formatos próprios; trocar a região deles poderia quebrar o visual. Efeito colateral: se o programa travar e deixar janelas recortadas, rodar de novo não as "conserta" (ficam como estão até serem reabertas).

## 2026-12-02 — Raio padrão 14 px, só os cantos de cima
**Motivo:** teste visual do usuário com 8, 10, 12 e 14: 14 ficou melhor (8, o valor do Windows 11, pareceu pouco no recorte serrilhado). Preferência por arredondar só em cima. Os quatro cantos continuam disponíveis com `--todos`.
**Como funciona:** o retângulo arredondado é esticado para baixo da janela pelo tamanho do diâmetro; os cantos de baixo ficam fora da área visível.

## 2026-12-02 — Etiqueta nas janelas arredondadas (`SetPropW`)
**Motivo:** reconhecer o nosso recorte mesmo depois de o programa morrer sem restaurar (ver BUGS.md).

## 2026-12-02 — Desligar a moldura/sombra do DWM nas janelas arredondadas
**Motivo:** o DWM desenhava a sombra e a borda no formato quadrado, deixando um "fantasma" fora da curva (ver BUGS.md). Ordem obrigatória: medir a moldura → desligar a sombra → aplicar o recorte. Ao restaurar, a política volta ao padrão.
**Custo aceito:** a janela arredondada fica sem sombra (já era esperado no PRD).

## 2026-12-02 — Recortar 1 px para dentro
**Motivo:** esconder a borda reta de 1 px que o Windows 10 desenha em volta da janela e que ficaria cortada pela curva.

## 2026-12-02 — Acompanhar janelas com `SetWinEventHook` + laço de mensagens
**Como:** um único hook para os eventos de `EVENT_OBJECT_DESTROY` até `EVENT_OBJECT_LOCATIONCHANGE` (abrir, mostrar, mudar estado, mover/redimensionar, fechar), fora do processo das janelas (`WINEVENT_OUTOFCONTEXT`). Só janelas principais (`GetAncestor(GA_ROOT)`). O Enter é lido numa thread separada, que manda `WM_QUIT` para o laço.
**Motivo:** reage na hora e fica parado (0 ms de CPU) quando nada acontece.

## 2026-12-02 — Guardar as bordas invisíveis de cada janela
**Motivo:** depois que a sombra do DWM é desligada, o Windows passa a informar a janela inteira como "visível", e durante animações informa valores errados. Medimos uma vez, validamos (esquerda = direita = base) e guardamos até a janela fechar.

## 2026-12-02 — Limite de 5 refações em 2 s por janela
**Motivo:** evitar o "cabo de guerra" com apps que desfazem o recorte (ver BUGS.md). Preferimos deixar uma janela sem arredondar a travar o programa.

## 2026-12-02 — Ícone na bandeja com janela escondida
**Como:** uma janela que nunca aparece (classe `RoundedWindows.Bandeja`) recebe os cliques do ícone (`Shell_NotifyIconW`). Menu: Arredondar janelas (liga/desliga), Iniciar com o Windows, Sair. Recoloca o ícone se o Explorer reiniciar (`TaskbarCreated`). Ao desligar/sair do Windows (`WM_ENDSESSION`), restaura as janelas.

## 2026-12-02 — Ícone desenhado no código
**Motivo:** embutir um `.ico` exige uma ferramenta de recursos (windres/rc) que o toolchain GNU sem MinGW não tem. O ícone é desenhado pixel a pixel (4x4 amostras por pixel para suavizar a curva): azul = ligado, cinza = desligado.

## 2026-12-02 — Sem console na versão release
**Como:** `windows_subsystem = "windows"` só fora do modo debug; `cargo run` continua mostrando as mensagens. Para sair sem o menu: `rounded-windows.exe --sair` (acha a janela escondida e manda fechar). Os testes automáticos usam isso.

## 2026-12-02 — Uma instância só (mutex com nome)
**Motivo:** duas cópias brigariam pelas mesmas janelas. A segunda mostra um aviso e fecha.

## 2026-12-02 — Iniciar com o Windows pela chave `Run` do usuário
**Motivo:** não precisa de administrador e vale só para o usuário atual. Grava o caminho do `.exe` atual; por isso o ideal é rodar de uma pasta fixa, não de `target\release` (que muda a cada compilação).

## 2026-12-02 — Proteção para jogos pela classe da janela
**Motivo:** pergunta do usuário sobre banimento em jogos online. Janelas de jogos/motores conhecidos (`RiotWindowClass`, `UnrealWindow`, `UnityWndClass`, `SDL_app`, ...) são ignoradas por completo, inclusive em modo janela; é a primeira coisa conferida.
**Por que pela classe:** saber o nome do `.exe` exigiria abrir o processo do jogo (`OpenProcess`), exatamente o tipo de ação que anti-cheats vigiam. A classe da janela é lida sem tocar no processo.
**Teste:** janela falsa `UnityWndClass` ignorada; janela comum de controle arredondada.

## 2026-12-02 — Instalação em `%LOCALAPPDATA%\RoundedWindows` (`instalar.ps1`)
**Motivo:** o "Iniciar com o Windows" precisa de um caminho fixo; `target\release` muda a cada compilação. O script compila, fecha a versão antiga (`--sair`), copia, ajusta o início automático (se já estava ligado ou com `-IniciarComWindows`) e abre. `-Desinstalar` desfaz tudo. Sem administrador.

## 2026-12-02 — Desenvolvimento direto na branch `main` no início
**Motivo:** repositório novo, sem histórico. Branches passam a ser usadas quando o código começar a evoluir.

## 2026-12-02 — Publicar versões com skill + script + aprovação (`/publicar-versao`)
**Motivo:** semana 04–05 do roadmap (dar ferramentas ao agente). O que tem resposta certa (conferir main, compilar, testar, listar commits, SHA-256) fica num script PowerShell, sem IA; a IA só escolhe o número da versão e escreve as notas; nada público acontece sem o "sim" do usuário. Detalhes e comparação antes/depois em `PUBLICAR.md`.
**Alternativas descartadas:** GitHub Actions publicando a cada tag (mais automático, mas sem a etapa de aprovação/notas da IA, que era o objetivo da semana); a IA rodar tudo "de cabeça" (não confiável para checagens).

## 2026-12-02 — Permissões do projeto só com "perguntar" e "bloquear"
**Motivo:** a integração com o GitHub precisa de permissões restritas. `.claude/settings.json` não tem nenhuma regra "permitir": push, tag, release e merge sempre perguntam; force-push, apagar tags/releases e apagar o repositório são bloqueados.

## 2026-12-02 — Versão: SemVer, começando em 0.1.0
**Motivo:** padrão conhecido (MAIOR.MENOR.CORREÇÃO). Enquanto for `0.x`, o programa ainda pode mudar de comportamento. O número no `Cargo.toml` acompanha a tag (`v0.1.0`).
