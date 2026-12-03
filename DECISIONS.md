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

## 2026-12-02 — Desenvolvimento direto na branch `main` no início
**Motivo:** repositório novo, sem histórico. Branches passam a ser usadas quando o código começar a evoluir.
