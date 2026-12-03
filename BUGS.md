# Histórico de bugs

Formato: data — sintoma — causa — correção — como evitar de novo.

## 2026-12-02 — Arquivos do projeto gravados como zeros
**Sintoma:** depois do `cargo new`, `.git/HEAD`, `Cargo.toml`, `.gitignore` e `src/main.rs` tinham o tamanho certo, mas todo o conteúdo era byte `0`. O Git dizia "not a git repository".
**Causa:** desconhecida. Provavelmente a gravação no disco `B:` não foi concluída (cache do disco ou desligamento). Os arquivos chegaram a compilar antes de aparecerem zerados.
**Correção:** apagados e recriados; repositório Git recriado com `git init -b main`.
**Como evitar de novo:** se aparecer de novo, verificar a saúde do disco `B:` (`chkdsk B:` e SMART) e considerar mover o projeto para outro disco.
