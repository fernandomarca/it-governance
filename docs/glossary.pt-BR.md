# Glossário (linguagem ubíqua)

🇺🇸 [English version](glossary.md)

Os termos abaixo significam exatamente isto no código, nos testes, na API e nas conversas. Quando um
termo mudar, mude aqui primeiro e depois no código. Os nomes no código ficam em inglês. Acrescente
uma seção para cada bounded context que você criar.

## Compartilhado

| Termo (código) | Significado | No código |
| --- | --- | --- |
| Actor (ator) | Quem executa um caso de uso, com seu id e se é admin. Sem autenticação por enquanto, é sempre o ator anônimo (id nulo, sem admin); a identidade virá do Keycloak. | `application::Actor` |
| System actor (ator do sistema) | A própria aplicação, para trabalho que nenhuma pessoa iniciou (reagir a um evento). Tem permissão de admin. | `Actor::system()` |
| Domain rule (regra de domínio) | Regra de negócio garantida pelo domínio; quebrá-la gera um código estável, como `change_management.invalid_gmud_number`. | `domain::shared::DomainRule` |
| Version (versão) | Quantas vezes um agregado foi gravado. Uma escrita baseada em versão antiga é recusada (`409`, `conflict.stale_version`). | `version()` nos agregados |
| Outbox message (mensagem do outbox) | Evento de domínio gravado junto com a mudança que o causou e entregue após o commit. | tabela `outbox_messages` |
| Integration event (evento de integração) | Evento que outros contextos e sistemas podem consumir, identificado por tipo e versão; seu JSON é um contrato. | `outbox::IntegrationEvent`, `GmudCreatedV1` |
| Set-aside message (mensagem posta de lado) | Mensagem do outbox que falhou `MAX_ATTEMPTS` vezes; espera o `outbox:retry`. | `failed_at` |
| Inbox | O registro de qual consumidor já processou qual mensagem, para ignorar reentregas. | `inbox::once`, tabela `inbox_messages` |
| Consumer (consumidor) | Código de um contexto que reage a um evento de outro, com tipos próprios (camada anticorrupção). | `<contexto>/consumers.rs` |
| Correlation id (id de correlação) | O id da requisição que originou um trabalho, levado para jobs e mensagens do outbox. | `X-Request-Id`, `correlation_id` |

## Contexto change_management

| Termo (código) | Significado | No código |
| --- | --- | --- |
| Gmud | Requisição de mudança (RDM) submetida ao CCM: janela, escopo, riscos, cronograma e planos de validação e comunicação. Número `GMUD-<ano>-<12 últimos dígitos do id UUIDv7>`, atribuído na criação, único e imutável. Nasce sem decisão do CCM. A remoção é lógica (`deleted_at`): a GMUD some das telas e da API, mas a linha continua no banco. | `domain::change_management::Gmud` |
| Decide gmud | Registro da decisão do CCM (aprovada ou rejeitada), com quem registrou e ressalvas. É definitiva para cada avaliação: de "aguardando" vai uma única vez para aprovada ou rejeitada; uma segunda decisão é recusada (`change_management.gmud_already_decided`, `409`). Aprovada, a GMUD fica travada para edição (`change_management.gmud_approved_locked`, `409`). Rejeitada, pode ser editada: ao salvar, a decisão é limpa e ela volta a aguardar uma nova avaliação (auditoria `resubmitted`). Tela própria (`/gmuds/{id}/decision`), usada em outro momento que a criação; a edição da GMUD não altera a decisão. | `application::change_management::DecideGmud` |
| List gmud history | Auditoria da GMUD em `gmud_audit_logs`: um registro por criação, edição, decisão ou remoção, gravado na mesma transação da alteração. Sobrevive à remoção da GMUD. | `application::change_management::ListGmudHistory` |
