# Rounded Windows

Programa leve para Windows 10 que deixa os cantos das janelas arredondados, no estilo do Windows 11.

> **Status:** completo conforme o [PRD](PRD.md). Roda em segundo plano com ícone na bandeja e acompanha as janelas (abrir, redimensionar, maximizar, minimizar).

## Como usar
Execute `rounded-windows.exe`. Um ícone aparece perto do relógio (se não aparecer, olhe nos ícones ocultos, na setinha `^`). Clique nele:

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

## Documentos do projeto
- [PRD.md](PRD.md): requisitos e critérios de aceite
- [DECISIONS.md](DECISIONS.md): decisões técnicas e motivos
- [BUGS.md](BUGS.md): histórico de bugs
- [AGENTS.md](AGENTS.md): instruções para agentes de IA
