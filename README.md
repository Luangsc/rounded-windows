# Rounded Windows

Programa leve para Windows 10 que deixa os cantos das janelas arredondados, no estilo do Windows 11.

> **Status:** em desenvolvimento. Arredonda as janelas abertas e acompanha as novas (abrir, redimensionar, maximizar, minimizar). Restaura tudo ao apertar Enter (ou fechar o console). Ainda não tem ícone na bandeja.

## Como vai funcionar
- Roda em segundo plano, com um ícone na bandeja (perto do relógio).
- Arredonda as janelas normais; janelas maximizadas ficam com canto reto.
- Ligar/Desligar e Sair pelo ícone. Ao sair, tudo volta ao normal.

Detalhes e limitações em [PRD.md](PRD.md).

## Compilar
Requer [Rust](https://rustup.rs) (toolchain `stable-x86_64-pc-windows-gnu`).

```
cargo build --release
target\release\rounded-windows.exe
```

## Opções
```
rounded-windows.exe            # raio 14, só os cantos de cima
rounded-windows.exe 10         # outro raio (1 a 50)
rounded-windows.exe --todos    # arredonda os quatro cantos
```

## Documentos do projeto
- [PRD.md](PRD.md): requisitos e critérios de aceite
- [DECISIONS.md](DECISIONS.md): decisões técnicas e motivos
- [BUGS.md](BUGS.md): histórico de bugs
- [AGENTS.md](AGENTS.md): instruções para agentes de IA
