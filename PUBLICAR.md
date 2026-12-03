# Publicar uma versão

No Claude Code, dentro da pasta do projeto:

```
/publicar-versao           # publica de verdade (pede sua aprovação antes)
/publicar-versao simular   # ensaio: faz tudo menos publicar
```

## Como o fluxo funciona

| Etapa | Quem faz | Onde |
|---|---|---|
| **Gatilho** | você digita `/publicar-versao` | — |
| Conferir main, compilar, rodar os 11 testes, listar commits/PRs, SHA-256 do .exe | script (sempre igual, sem IA) | [`scripts/preparar-versao.ps1`](scripts/preparar-versao.ps1) |
| **Transformação:** escolher o número da versão e escrever as notas em português | IA | [`.claude/skills/publicar-versao/SKILL.md`](.claude/skills/publicar-versao/SKILL.md) |
| Aprovar | **você** | pergunta na conversa |
| **Resultado:** tag + Release no GitHub com o `.exe` | comandos visíveis, um por vez | GitHub |

## Permissões restritas

O arquivo [`.claude/settings.json`](.claude/settings.json) só **aperta** as regras, nunca afrouxa (não tem nenhuma regra "permitir"):

- **Sempre pergunta antes:** `git push`, `git tag`, `gh release create` e `gh pr merge`. Vale mesmo que alguém tenha liberado esses comandos em outro lugar.
- **Bloqueado:**
  - `git push --force` / `-f`;
  - apagar tags (`git tag -d`, `git push --delete`);
  - `gh release delete`;
  - `gh repo delete`.

  Se precisar disso um dia, é você quem faz, à mão.

Assim existem duas travas independentes:
1. A skill manda a IA pedir aprovação.
2. Mesmo se a IA "esquecer", o Claude Code pergunta antes de cada comando público.

## Antes e depois da skill

**Antes**, sem a skill, publicar dependia de lembrar e digitar cada passo:

| | Sem a skill | Com a skill |
|---|---|---|
| Passos digitados por você | ~8 comandos (build, testes, conferir branch, tag, push, release, anexar .exe, escrever notas) | 1 comando + 1 aprovação |
| Testes antes de publicar | só se alguém lembrar | obrigatórios: o script para se algum falhar |
| Publicar de branch errada ou com código não enviado | possível | o script recusa (testado: "publique a partir da main") |
| Notas da versão | escritas na hora, sem padrão | mesmo formato sempre, a partir dos PRs reais, em português |
| SHA-256 do .exe | normalmente esquecido | sempre nas notas |
| Ação pública sem você ver | possível | impossível: aprovação na conversa + regras "ask" |

**Medido na simulação (2026-12-02):** o script levou cerca de 1,5 minuto (compilar + 11 testes) e gerou `dados.json` com 9 commits, 5 PRs, .exe de 272 KB e SHA-256. Pasta do projeto continuou limpa. Sem `-Simular`, numa branch que não é a main, parou na hora com o motivo.

**Limites (honesto):**
- A parte da IA (número da versão e texto das notas) não é determinística: duas execuções podem escrever notas um pouco diferentes. Por isso existe a aprovação.
- As garantias "duras" estão no script e nas regras de permissão, não no texto da skill.
- As regras de permissão comparam o texto do comando. Um jeito muito diferente de chamar o mesmo programa poderia escapar delas, mas a aprovação na conversa continua valendo.
- O `.claude/settings.json` só vale em sessões do Claude Code abertas depois que ele existe.
