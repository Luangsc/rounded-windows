---
name: publicar-versao
description: Publica uma nova versão do Rounded Windows no GitHub (tag + Release com o .exe), com notas em português e aprovação do usuário antes de qualquer ação pública. Use "/publicar-versao simular" para ensaiar sem publicar nada.
disable-model-invocation: true
---

# Publicar uma versão do Rounded Windows

Fluxo: **gatilho** (o usuário digita `/publicar-versao`) → **dados** (script) → **transformação** (você escreve as notas) → **aprovação** (usuário) → **resultado** (Release no GitHub).

Divisão de trabalho, que não deve ser trocada:
- O **script** faz o que tem resposta certa: conferir a branch, compilar, testar, listar commits e calcular o SHA-256. Não refaça isso "de cabeça".
- **Você** decide o número da versão e escreve as notas. Use só os dados do script.
- O **usuário** aprova. Nada público acontece sem um "sim" dele **nesta conversa**.

Fale sempre em português, com linguagem simples: o usuário está aprendendo.

## Modo simulação

Se o argumento for `simular` (`$ARGUMENTS` contém "simular"):
- rode o script com `-Simular`;
- faça os passos 1 a 3 normalmente;
- no lugar dos passos 4 a 6, **mostre** os comandos que seriam rodados, sem rodar nenhum.

Nesse modo não crie tag, não faça push, não crie Release e não altere arquivos versionados.

## Passo 1: preparar (determinístico)

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\preparar-versao.ps1
```

- Leva cerca de 1 minuto (compila e roda os 11 testes).
- Se terminar com `PARADO: ...`, **pare o fluxo**. Explique o motivo ao usuário e diga como resolver. Não tente contornar (não pule testes, não troque de branch sozinho, não descarte mudanças dele).
- Se der certo, leia `target\versao\dados.json`.

## Passo 2: versão e notas (você)

**Número da versão** ([SemVer](https://semver.org/lang/pt-BR/), `MAIOR.MENOR.CORREÇÃO`):
- Sem `ultima_tag`: é a primeira versão pública. Proponha a que está em `versao_no_cargo`.
- Só correções de bug desde a última tag: suba a CORREÇÃO (0.1.0 → 0.1.1).
- Algo novo que o usuário percebe: suba a MENOR (0.1.1 → 0.2.0).
- Enquanto estiver em `0.x`, não suba a MAIOR sem o usuário pedir.

**Notas** (escreva em `target\versao\notas.md`, em português):
- Um parágrafo curto dizendo o que o programa faz (útil para quem chega pela página de Releases).
- "Novidades": o que mudou **para quem usa**, a partir dos `prs` e `commits`. Agrupe; não copie a lista de commits. Cite os PRs (#1, #2, ...).
- "Como instalar": baixar `rounded-windows.exe` e abrir; o ícone aparece na bandeja.
- "Jogos": janelas de jogos conhecidos nunca são tocadas; mesmo assim, desligue pelo ícone antes de jogar algo fora da lista.
- "Verificação": o resultado dos testes (`testes`) e o SHA-256 do .exe (`exe.sha256`).
- Não invente nada que não esteja nos dados. Se um commit não for claro, deixe-o de fora ou pergunte.

## Passo 3: aprovação (usuário)

Mostre ao usuário, numa mensagem:
- a versão proposta e o porquê, em uma linha;
- as notas completas;
- os comandos que serão rodados no passo 5.

Depois pergunte com `AskUserQuestion`, com estas opções: "Publicar", "Mudar a versão", "Mudar as notas" e "Cancelar".
- Só siga para o passo 4 com "Publicar".
- Pedido de mudança: refaça, mostre de novo e pergunte de novo.
- "Cancelar": pare e diga que nada foi publicado.

## Passo 4: número da versão no código (só se mudou)

Se a versão aprovada for diferente de `versao_no_cargo`:
1. Troque `version` em `Cargo.toml`.
2. Rode `cargo build --release`, que atualiza o `Cargo.lock`.
3. Faça um commit "Versão X.Y.Z" com os dois arquivos.
4. `git push origin main`.
5. Rode o passo 1 de novo (sem `-Simular`), para o .exe ser compilado exatamente desse commit.
6. Atualize o SHA-256 nas notas.

Se for igual, pule este passo.

## Passo 5: publicar (comandos visíveis, um por vez)

Antes de cada comando, confira que `dados.json` tem `simulacao: false`, `commit` igual ao `git rev-parse --short HEAD` e `versao_no_cargo` igual à versão aprovada.

```
git tag -a vX.Y.Z -m "Versão X.Y.Z"
git push origin vX.Y.Z
gh release create vX.Y.Z target\versao\rounded-windows.exe --title "Rounded Windows X.Y.Z" --notes-file target\versao\notas.md
```

Rode um comando por vez. Se um falhar, pare, mostre o erro e **não** tente apagar tag ou release sozinho; pergunte ao usuário.

## Passo 6: conferir e contar

- `gh release view vX.Y.Z` deve mostrar o arquivo anexado.
- Dê ao usuário o link da Release e um resumo de 2 a 3 linhas: versão, testes e SHA-256.
