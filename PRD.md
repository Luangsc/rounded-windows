# PRD — Rounded Windows

## Problema
No Windows 10, todas as janelas têm cantos retos. No Windows 11 elas têm cantos arredondados, e eu prefiro esse visual. O Windows 10 não tem nenhuma opção nativa para mudar isso.

## Objetivo
Um programa leve, que roda em segundo plano, deixa os cantos das janelas normais arredondados (parecido com o Windows 11) e não atrapalha o uso do computador.

## Usuário
Eu mesmo (Windows 10 Pro, uso diário: Explorer, navegador, apps comuns).

## Entrada
- As janelas abertas no momento e as que forem abertas depois.
- O raio do canto (padrão: 14 px, ajustado à escala/DPI do monitor).
- Quais cantos arredondar (padrão: só os dois de cima; opção `--todos` para os quatro).
- Uma lista de programas para ignorar (opcional).

## Saída
- Cada janela "normal" com os cantos de cima arredondados (ou os 4, com `--todos`).
- O arredondamento é refeito quando a janela é aberta, movida ou redimensionada.
- Um ícone na bandeja (perto do relógio) com: **Ligar/Desligar** e **Sair**.

## O que é uma janela "normal"
- Visível, com barra de título ou borda redimensionável.
- **Não** é: menu, tooltip, barra de tarefas, área de trabalho, janela-ferramenta, popup sem borda.
- **Não** está maximizada nem em tela cheia (nesses casos o canto fica reto, como no Windows 11).

## Critérios de aceite
1. Ao iniciar, as janelas abertas do Explorer, Bloco de Notas e navegador ficam com cantos arredondados.
2. Uma janela aberta depois do programa já rodando também fica arredondada.
3. Ao redimensionar uma janela, os cantos continuam corretos (sem "cortar" o conteúdo errado).
4. Ao maximizar, o canto fica reto. Ao restaurar, volta a ficar arredondado.
5. Menus, tooltips, barra de tarefas e jogos não são alterados: jogos em tela cheia e também em modo janela (reconhecidos pelo tipo de janela do jogo/motor, sem abrir o processo do jogo).
6. **Desligar** ou **Sair** pela bandeja devolve todas as janelas ao formato original.
7. O programa usa menos de 5 MB de memória própria (privada) e praticamente 0% de CPU parado. (Medido em 2026-12-02: 1,1 MB privada; 0–16 ms de CPU em 3 s parado.)
8. Se o programa fechar inesperadamente, nenhuma janela fica "quebrada" (no pior caso, fica com o canto arredondado até ser redimensionada ou reaberta).

## O que conta como erro
- Janela maximizada ou em tela cheia ficar arredondada.
- Menu, tooltip ou barra de tarefas ser recortado.
- Uma janela piscar, travar ou ter o conteúdo cortado no lugar errado.
- Uso alto de CPU ou memória crescendo sem parar (vazamento).
- Janelas continuarem alteradas depois de sair do programa.

## Limitações conhecidas (aceitas)
- O Windows 10 não tem API de cantos arredondados. Usamos recorte de região, que deixa a borda **levemente serrilhada** e **remove a sombra** da janela (a sombra do DWM é desligada de propósito, para não sobrar o contorno quadrado fora da curva).
- Programas rodando **como administrador** só são alterados se este programa também rodar como administrador.
- Alguns apps com desenho próprio (ex.: certos jogos, apps UWP) podem não aceitar o recorte.
- **Anti-cheat:** não há garantia de que nenhum anti-cheat reclame. O programa não lê/escreve memória, não injeta código e não abre processos de jogos; só muda o formato de janelas comuns, e janelas de jogos conhecidos são ignoradas por completo. Um jogo que não esteja na lista e rode em modo janela seria arredondado: nesse caso, desligue pelo ícone antes de jogar.

## Fora do escopo (por enquanto)
- Sombra e suavização (anti-aliasing) idênticas ao Windows 11.
- Arredondar a barra de tarefas ou menus.
- Interface gráfica de configurações (raio e cantos são opções na linha de comando).

## Tipo de tarefa
Determinística: sempre a mesma regra para a mesma janela. **Não precisa de IA**; é um programa comum.
