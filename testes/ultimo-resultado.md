# Último resultado dos testes automáticos

- Data: 2026-12-02 22:20
- Programa testado: `rounded-windows.exe` (272 KB)
- Resumo: **11 de 11 passaram**

| # | Cenário | Resultado | Detalhe |
|---|---|---|---|
| 1 | Janela comum é arredondada ao iniciar | PASSOU | janela 500x350, recorte 8,1 até 492,342, etiqueta sim |
| 2 | Redimensionar refaz o recorte no novo tamanho | PASSOU | janela 700x500, recorte 8,1 até 692,492, etiqueta sim |
| 3 | Maximizar deixa reto; restaurar arredonda de novo | PASSOU | maximizada: janela 1936x1096, recorte nenhum, etiqueta não ; restaurada: janela 700x500, recorte 8,1 até 692,492, etiqueta sim |
| 4 | Minimizar deixa normal; voltar arredonda de novo | PASSOU | minimizada sem recorte: True ; depois: janela 700x500, recorte 8,1 até 692,492, etiqueta sim |
| 5 | Janela de jogo (UnityWndClass) nunca é tocada | PASSOU | janela 500x350, recorte nenhum, etiqueta não |
| 6 | Sair restaura tudo | PASSOU | saiu: True ; janelas com etiqueta: 0 |
| 7 | Programa morto: a próxima execução limpa tudo (regressão) | PASSOU | recorte ficou após matar: True ; etiquetas no fim: 0 |
| 8 | App que desfaz o recorte: desiste sem travar (regressão) | PASSOU | desistiu: True ; CPU depois: 16 ms ; saiu: True |
| 9 | Segunda cópia avisa e fecha; a primeira continua | PASSOU | aviso: True ; segunda fechou: True ; primeira viva: True |
| 10 | Em repouso: CPU quase zero e memória própria < 5 MB | PASSOU | CPU em 3 s: 31 ms ; memória privada: 1.4 MB |
| 11 | Opções inválidas (abc, 999): usa o padrão e não quebra | PASSOU | rodando: True ; janela 700x500, recorte 8,1 até 692,492, etiqueta sim |
