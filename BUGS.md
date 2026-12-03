# Histórico de bugs

Formato: data — sintoma — causa — correção — como evitar de novo.

## 2026-12-02 — Arquivos do projeto gravados como zeros
**Sintoma:** depois do `cargo new`, `.git/HEAD`, `Cargo.toml`, `.gitignore` e `src/main.rs` tinham o tamanho certo, mas todo o conteúdo era byte `0`. O Git dizia "not a git repository".
**Causa:** desconhecida. Provavelmente a gravação no disco `B:` não foi concluída (cache do disco ou desligamento). Os arquivos chegaram a compilar antes de aparecerem zerados.
**Correção:** apagados e recriados; repositório Git recriado com `git init -b main`.
**Como evitar de novo:** se aparecer de novo, verificar a saúde do disco `B:` (`chkdsk B:` e SMART) e considerar mover o projeto para outro disco.

## 2026-12-02 — Build falha: `dlltool.exe: program not found`
**Sintoma:** `cargo build` falhava ao compilar o crate `windows-sys`.
**Causa:** `windows-sys` usa `raw-dylib`, que no alvo GNU precisa do `dlltool` (MinGW), não incluído no Rust.
**Correção:** removido o `windows-sys`; funções declaradas em `src/win32.rs`.
**Como evitar de novo:** antes de adicionar um crate que chame a API do Windows, verificar se ele compila no alvo GNU sem MinGW.

## 2026-12-02 — Janelas ficaram arredondadas depois que o programa fechou
**Sintoma:** Discord e WhatsApp continuaram arredondados depois do primeiro teste. Na execução seguinte, o programa não mexia mais neles (0 arredondadas).
**Causa:** o programa foi encerrado sem passar pela restauração (provavelmente fechado junto com a aba do terminal). Na próxima execução, a regra "não mexer em janelas que já têm forma própria" confundiu o nosso recorte com o do app.
**Correção:** cada janela arredondada recebe uma etiqueta invisível (`SetPropW`, nome `RoundedWindows.Arredondada`) que continua lá mesmo se o programa morrer. Janelas com a etiqueta são reconhecidas como nossas: são arredondadas de novo ou restauradas (se agora estiverem maximizadas/minimizadas).
**Teste de regressão:** arredondar → matar o processo → rodar de novo → Enter. Resultado: 2 janelas reconhecidas e restauradas; 0 etiquetas sobrando.

## 2026-12-02 — Teste: janela não arredondada (falso alarme)
**Sintoma:** no primeiro teste o Discord não foi arredondado.
**Causa:** ele estava minimizado naquele momento (regra correta: minimizadas são ignoradas). No segundo teste foi arredondado.
**Observação:** a barra de tarefas do 2º monitor (`Shell_SecondaryTrayWnd`) às vezes tem região própria colocada pelo Windows. Não é nossa; está na lista de ignoradas.
