# Context map (mapa de contextos)

🇺🇸 [English version](context-map.md)

```mermaid
flowchart LR
    subgraph ChangeManagement["change_management"]
        G[Gmud · auditoria]
    end
    subgraph Shared["shared kernel"]
        R[DomainRule · RuleKind]
    end
    ChangeManagement -. usa .-> Shared
    ChangeManagement -- "eventos change_management.gmud_* (outbox)" --> Out((outros sistemas))
```

| Relação | Como |
| --- | --- |
| Shared kernel | Só `domain::shared` (`DomainRule`, `RuleKind`): o contrato de erro que todo contexto segue. Mantenha-o mínimo. |
| Integração | Os contextos publicam eventos versionados pelo outbox (`<contexto>.<evento>`, `event_version`); outros contextos reagem no seu `consumers.rs`, nunca às tabelas ou entidades uns dos outros. |

Regras garantidas por `tests/architecture.rs`:

- Um contexto nunca importa outro (em `domain`, `application` e `infrastructure`).
- `domain` e `application` nunca dependem do framework, nem indiretamente.

## Eventos publicados

Cada um é um tipo em `infrastructure::<contexto>::integration`. Uma versão só muda de forma
compatível (campos opcionais novos); fora isso, publique a próxima versão ao lado dela.

| Evento | Versão | Payload | Reações |
| --- | --- | --- | --- |
| `change_management.gmud_created` | 1 | `id` | — |
| `change_management.gmud_updated` | 1 | `id` | — |
| `change_management.gmud_removed` | 1 | `id` | — |
| `change_management.gmud_decided` | 1 | `id` (o CCM aprovou ou rejeitou) | — |

Um contexto novo ganha um módulo em cada crate: `cleanstack g context <contexto>`.
