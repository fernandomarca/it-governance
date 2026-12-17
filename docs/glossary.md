# Glossary (ubiquitous language)

🇧🇷 [Versão em português](glossary.pt-BR.md)

The words below mean exactly this in code, tests, API and conversations. When a term changes,
change it here first, then in the code. Add a section for each bounded context you create.

## Shared

| Term | Meaning | In code |
| --- | --- | --- |
| Actor | Whoever runs a use case, with their id and whether they are an admin. With no authentication yet, always the anonymous actor (nil id, not admin); the identity will come from Keycloak. | `application::Actor` |
| System actor | The application itself, for work no person started (reacting to an event). Has admin rights. | `Actor::system()` |
| Domain rule | A business rule the domain enforces; breaking it yields a stable code such as `change_management.invalid_gmud_number`. | `domain::shared::DomainRule` |
| Version | How many times an aggregate was stored. A write based on an older version is refused (`409`, `conflict.stale_version`). | `version()` on aggregates |
| Outbox message | A domain event stored with the change that caused it, delivered after the commit. | `outbox_messages` table |
| Integration event | An event other contexts and systems may consume, identified by type and version; its JSON is a contract. | `outbox::IntegrationEvent`, `GmudCreatedV1` |
| Set-aside message | An outbox message that failed `MAX_ATTEMPTS` times; it waits for `outbox:retry`. | `failed_at` |
| Inbox | The memory of which consumer already processed which message, so redeliveries are skipped. | `inbox::once`, `inbox_messages` table |
| Consumer | Code in one context that reacts to another context's event, through its own types (anticorruption layer). | `<context>/consumers.rs` |
| Correlation id | The id of the request that caused a piece of work, carried into jobs and outbox messages. | `X-Request-Id`, `correlation_id` |

## ChangeManagement context

| Term | Meaning | In code |
| --- | --- | --- |
| Gmud | Requisição de mudança (RDM) submetida ao CCM: janela, escopo, riscos, cronograma e planos de validação e comunicação. Número `GMUD-<ano>-<12 últimos dígitos do id UUIDv7>`, atribuído na criação, único e imutável. Nasce sem decisão do CCM. A remoção é lógica (`deleted_at`): a GMUD some das telas e da API, mas a linha continua no banco. | `domain::change_management::Gmud` |
| Decide gmud | Registro da decisão do CCM (aprovada ou rejeitada), com quem registrou e ressalvas. É definitiva para cada avaliação: de "aguardando" vai uma única vez para aprovada ou rejeitada; uma segunda decisão é recusada (`change_management.gmud_already_decided`, `409`). Aprovada, a GMUD fica travada para edição (`change_management.gmud_approved_locked`, `409`). Rejeitada, pode ser editada: ao salvar, a decisão é limpa e ela volta a aguardar uma nova avaliação (auditoria `resubmitted`). Tela própria (`/gmuds/{id}/decision`), usada em outro momento que a criação; a edição da GMUD não altera a decisão. | `application::change_management::DecideGmud` |
| List gmud history | Auditoria da GMUD em `gmud_audit_logs`: um registro por criação, edição, decisão ou remoção, gravado na mesma transação da alteração. Sobrevive à remoção da GMUD. | `application::change_management::ListGmudHistory` |
