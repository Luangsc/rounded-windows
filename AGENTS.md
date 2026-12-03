# Instruções para agentes (Claude, etc.)

## Projeto
Programa de bandeja para Windows 10 que arredonda os cantos das janelas. Requisitos em `PRD.md`.

## Stack
- Rust (edition 2024), toolchain `stable-x86_64-pc-windows-gnu`.
- Sem dependências externas: a API Win32 é declarada à mão em `src/win32.rs` (ver DECISIONS.md).
- `src/janelas.rs`: regras de quais janelas arredondar, arredondar e restaurar, estado de cada janela, ligar/desligar. `src/main.rs`: início, instância única, hook de eventos e laço de mensagens. `src/bandeja.rs`: ícone, menu e janela escondida. `src/inicio.rs`: iniciar com o Windows (registro).
- Release não tem console: para testes automáticos, feche com `rounded-windows.exe --sair` (não há mais "Enter para sair").
- Depuração: `set RW_DEBUG=1` antes de rodar mostra bordas medidas, eventos e recortes refeitos.
- Mensagens no console: use `diga!` (não `println!`, que derruba o programa se o console fechar).
- Binário único, sem instalador. Perfil release otimizado para tamanho (ver `Cargo.toml`).

## Comandos
- Compilar: `cargo build --release`
- Rodar: `target\release\rounded-windows.exe`

## Regras de trabalho
1. Mudanças pequenas: uma funcionalidade por vez, um commit por funcionalidade.
2. Antes de dizer "pronto", compile e mostre evidência (saída do build, teste manual descrito).
3. Não adicione dependências sem registrar o motivo em `DECISIONS.md`.
4. Toda decisão técnica nova vai em `DECISIONS.md`. Todo bug encontrado vai em `BUGS.md` (sintoma, causa, correção).
5. Depois de cada alteração, confira se `PRD.md`, `DECISIONS.md` e `BUGS.md` ainda estão corretos.
6. Ao sair, o programa sempre restaura as janelas (`SetWindowRgn(hwnd, NULL)`). Nunca quebre essa regra.
7. Código `unsafe` só em volta das chamadas Win32, com comentário curto explicando.
8. Explicações para o usuário em português, com linguagem simples (ele está aprendendo).
