# Banco de dados

PostgreSQL, schema **`itgovernance`**. Todas as tabelas do projeto ficam nele, inclusive as do
framework (`migrations`, `sessions`, `cache`, `jobs` (a fila), `outbox_messages` etc.). Não há tabela de usuários: a autenticação virá de um Keycloak à parte. Cada conexão executa
`CREATE SCHEMA IF NOT EXISTS itgovernance` e `SET search_path TO itgovernance`
(`src/config/database.rs`). Por isso as migrations, o `migrate:fresh` e os bancos de teste usam só
esse schema.

> Em produção, o usuário da aplicação precisa do privilégio `CREATE` no banco, ou o DBA cria o
> schema `itgovernance` antes da primeira migration.

Os nomes de tabelas e colunas estão em inglês. A descrição de cada um, em português, está nos
comentários do banco (`COMMENT ON`), visíveis em `\d+ itgovernance.gmuds` ou no DBeaver.

## `gmuds`

Uma linha por requisição de mudança (GMUD/RDM).

| Coluna | Conteúdo |
| --- | --- |
| `id` | UUIDv7, gerado pela aplicação. |
| `number` | `GMUD-<ano>-<12 últimos dígitos hexadecimais do id>`, como `GMUD-2026-b2456c376b39`. Único (índice `unique`) e imutável. O ano é o da criação, no horário de Brasília. |
| `title`, `ticket`, `change_date`, `start_time`, `end_time`, `estimated_duration` | Identificação e janela da mudança. |
| `requester`, `business_approver`, `owner`, `owner_email` | Envolvidos. |
| `change_type` | `normal`, `emergency` (emergencial) ou `standard` (padrão). |
| `reasons` | Lista JSON: `corrective`, `improvement`, `update`, `implementation`. |
| `impacted_areas`, `impacted_services`, `justification`, `configuration_items`, `solution` | Escopo e justificativa (texto). |
| `tested_in_staging`, `staging_evidence`, `tested_by` | Homologação. |
| `risks`, `schedule`, `validation_plan`, `communication_plan` | Tabelas do formulário, em JSON. |
| `execution_evidence` | Evidências de execução. |
| `ccm_decision`, `ccm_decided_by`, `ccm_notes` | Decisão do CCM (`approved`/`rejected`), quem registrou e ressalvas. Nulas enquanto aguarda o CCM. A decisão é registrada uma única vez por avaliação, pela tela do CCM. Aprovada, a GMUD não pode mais ser editada; rejeitada, editar limpa essas colunas e a reenvia ao CCM. |
| `version` | Controle de concorrência otimista. |
| `deleted_at` | Remoção lógica: quando a GMUD foi removida (UTC). Nula enquanto ativa; GMUDs removidas não aparecem nas telas nem na API, mas a linha e a auditoria continuam no banco. |

## `gmud_audit_logs`

Auditoria das GMUDs. A aplicação grava um registro por operação, na mesma transação da
alteração. Não há chave estrangeira para `gmuds`; como a remoção é lógica, a GMUD e a sua auditoria continuam no banco.

| Coluna | Conteúdo |
| --- | --- |
| `id` | Sequencial. |
| `gmud_id` | GMUD auditada. |
| `number` | Número da GMUD no momento da operação. |
| `operation` | `created`, `updated`, `resubmitted` (edição de uma GMUD rejeitada, que volta a aguardar o CCM), `decided` (decisão do CCM) ou `deleted`. |
| `version` | Versão da GMUD após a operação (na remoção, a versão removida). |
| `db_user` | Default `current_user`: o usuário do banco. |
| `performed_at` | Default `clock_timestamp()` em UTC. |

A identificação do usuário da aplicação (ator) entra aqui quando houver autenticação.
