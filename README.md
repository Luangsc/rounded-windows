# Rounded Windows

Programa leve para Windows 10 que deixa os cantos das janelas arredondados, no estilo do Windows 11.

> **Status:** completo conforme o [PRD](PRD.md). Roda em segundo plano com ícone na bandeja e acompanha as janelas (abrir, redimensionar, maximizar, minimizar).

## Instalar
No PowerShell, dentro da pasta do projeto:

```
.\instalar.ps1                     # compila, instala em %LOCALAPPDATA%\RoundedWindows e abre
.\instalar.ps1 -IniciarComWindows  # idem, e liga o início automático
.\instalar.ps1 -Desinstalar        # remove tudo
```

Rodar o `instalar.ps1` de novo atualiza para a versão atual do código.

## Jogos
Janelas de jogos conhecidos (League of Legends, Valorant, jogos Unity/Unreal, CS2, Minecraft, ...) **nunca são tocadas**, nem em modo janela. O programa não lê memória, não injeta código e não abre processos de jogos. Mesmo assim não há garantia sobre anti-cheats: se um jogo fora da lista rodar em modo janela, desligue pelo ícone antes de jogar.

## Como usar
Execute `rounded-windows.exe` (ou use o `instalar.ps1`). Um ícone aparece perto do relógio (se não aparecer, olhe nos ícones ocultos, na setinha `^`). Clique nele:

- **Arredondar janelas**: liga/desliga (ícone azul = ligado, cinza = desligado).
- **Iniciar com o Windows**: abre sozinho ao entrar no Windows.
- **Sair**: devolve todas as janelas ao normal e fecha.

Janelas maximizadas ficam com canto reto, como no Windows 11. Detalhes e limitações em [PRD.md](PRD.md).

## Opções
```
rounded-windows.exe            # raio 14, só os cantos de cima
rounded-windows.exe 10         # outro raio (1 a 50)
rounded-windows.exe --todos    # arredonda os quatro cantos
rounded-windows.exe --sair     # fecha a cópia que está rodando
```

## Compilar
Requer [Rust](https://rustup.rs) (toolchain `stable-x86_64-pc-windows-gnu`). Sem dependências externas.

```
cargo build --release
target\release\rounded-windows.exe
```

`cargo run` (modo debug) mantém o terminal aberto com as mensagens. Para ver detalhes: `set RW_DEBUG=1`.

## Testes
```
.\testes\rodar.ps1
```
11 cenários automáticos (incluindo falhas e regressões), cada um com PASSOU/FALHOU. Plano completo em [TESTES.md](TESTES.md); último resultado em [testes/ultimo-resultado.md](testes/ultimo-resultado.md).

## Publicar uma versão
No Claude Code: `/publicar-versao` (ou `/publicar-versao simular` para ensaiar). O script confere tudo e roda os testes, a IA escreve as notas e só publica depois da sua aprovação. Detalhes em [PUBLICAR.md](PUBLICAR.md).

## Documentos do projeto
- [PRD.md](PRD.md): requisitos e critérios de aceite
- [PUBLICAR.md](PUBLICAR.md): como publicar uma versão (e antes/depois da skill)
- [TESTES.md](TESTES.md): cenários de teste e resultados
- [DECISIONS.md](DECISIONS.md): decisões técnicas e motivos
- [BUGS.md](BUGS.md): histórico de bugs
- [AGENTS.md](AGENTS.md): instruções para agentes de IA
