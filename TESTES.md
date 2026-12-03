# Plano de testes (QA)

Como saber se o Rounded Windows funciona, incluindo os casos de falha.

## Como rodar os testes automáticos

```
cargo build --release
.\testes\rodar.ps1
```

- Cada cenário mostra **PASSOU** ou **FALHOU** sozinho (com o motivo).
- O resultado vai para [`testes/ultimo-resultado.md`](testes/ultimo-resultado.md).
- Os testes usam **janelas falsas** criadas só para isso (`testes/janela_falsa.ps1`), para não depender dos apps abertos. Uma delas imita um jogo (classe `UnityWndClass`).
- Se o programa instalado estiver rodando, ele é fechado antes e reaberto no fim.
- Enquanto os testes rodam, as janelas do seu computador também são arredondadas e restauradas algumas vezes (o programa age em todas).

## Cenários

| # | Cenário | Tipo | Esperado | Como é verificado |
|---|---|---|---|---|
| 1 | Janela comum ao iniciar | automático | arredondada | recorte nosso, dentro da janela, cortando as bordas invisíveis |
| 2 | Redimensionar | automático | recorte refeito no novo tamanho | 500x350 → 700x500: recorte `8,1 até 692,492` |
| 3 | Maximizar / restaurar | automático | reto quando maximizada; arredonda de novo ao restaurar | sem recorte nem etiqueta maximizada |
| 4 | Minimizar / voltar | automático | normal minimizada; arredonda ao voltar | idem |
| 5 | Janela de jogo | automático | **nunca** tocada | janela `UnityWndClass` sem recorte e sem etiqueta |
| 6 | Sair | automático | tudo volta ao normal | 0 janelas com etiqueta no fim |
| 7 | **Falha:** programa morto sem restaurar | automático (regressão) | próxima execução limpa | recorte fica após matar; some depois de rodar e sair de novo |
| 8 | **Falha:** app desfaz o recorte sem parar | automático (regressão) | desiste da janela, sem travar | 30 "brigas" → janela normal, CPU ≈ 0, sai pelo `--sair` |
| 9 | **Falha:** abrir duas cópias | automático | segunda avisa e fecha; primeira continua | aviso encontrado e fechado; primeira ainda rodando |
| 10 | Consumo em repouso | automático | CPU ≈ 0; memória própria < 5 MB | CPU em 3 s < 50 ms; memória privada < 5 MB |
| 11 | **Falha:** opções inválidas (`abc`, `999`) | automático | usa o padrão e não quebra | programa rodando e janela arredondada |
| 12 | Sem contorno "fantasma", canto preto ou faixa clara | manual | canto limpo com fundo claro atrás | conferido pelo usuário (Discord, WhatsApp) |
| 13 | Barra de título de janelas comuns | manual | aparência normal | conferido pelo usuário (Explorador de Arquivos) |
| 14 | Ícone e menu da bandeja | manual | ícone azul/cinza; ligar/desligar; sair | conferido pelo usuário |

Os cenários 12 a 14 dependem de olhar a tela, por isso são manuais.

## O teste também precisa falhar

Um teste que nunca falha não prova nada. Em 2026-12-02 a proteção para jogos foi desligada de propósito numa cópia do programa e os testes rodaram contra ela:

- **Cenário 5 FALHOU** ("Jogo Falso" ficou arredondado), e só ele. Os outros 10 passaram.
- Com o código correto de volta: 11 de 11 passaram.

## Bugs que viraram testes de regressão

| Bug (ver [BUGS.md](BUGS.md)) | Teste |
|---|---|
| Janelas ficaram arredondadas depois que o programa fechou | cenário 7 |
| Programa travado em "cabo de guerra" com o Spotify | cenário 8 |
| Recorte errado ao abrir / voltar do minimizado | cenários 1 e 4 |
| Tema do Windows trocava o recorte por um quadrado | cenários 2 e 3 |

## Histórico de execuções

| Data | Resultado | Observação |
|---|---|---|
| 2026-12-02 | 11/11 | primeira execução; corrigidos 2 problemas **no próprio teste** (detalhe lido depois de fechar o programa; mensagens misturadas) |
| 2026-12-02 | 10/11 | versão quebrada de propósito (sem proteção para jogos): cenário 5 falhou, como esperado |
| 2026-12-02 | 11/11 | versão correta; relatório em `testes/ultimo-resultado.md` |
