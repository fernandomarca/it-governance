use laravel::db;
use laravel::db::Transaction;

/// GMUDs (requisições de mudança) e a sua auditoria, no schema `itgovernance` (o `search_path` da
/// conexão, ver `src/config/database.rs`).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gmuds", |table| {
            table.comment("Requisições de mudança (GMUD/RDM) submetidas ao CCM.");
            table.uuid("id").primary().comment("Identificador UUIDv7.");
            table
                .string("number")
                .unique()
                .comment("Número da GMUD: GMUD-<ano>-<12 últimos dígitos do id>. Único e imutável.");
            table.string("title").comment("Título da mudança.");
            table.string("ticket").comment("Nº do chamado GLPI / work item.");
            table.date("change_date").comment("Data da mudança.");
            table.string("start_time").comment("Hora de início prevista (HH:MM).");
            table.string("end_time").comment("Hora de fim prevista (HH:MM).");
            table
                .string("estimated_duration")
                .nullable()
                .comment("Duração estimada da janela.");
            table.text("impacted_areas").comment("Área(s) de negócio impactada(s), uma por linha.");
            table.string("requester").comment("Solicitante.");
            table
                .string("business_approver")
                .nullable()
                .comment("Aprovador da área de negócio (alinhamento).");
            table.text("impacted_services").comment("Serviço(s) impactado(s), um por linha.");
            table.boolean("tested_in_staging").comment("Testado em homologação.");
            table
                .text("staging_evidence")
                .nullable()
                .comment("Evidências da homologação (links).");
            table.text("tested_by").nullable().comment("Quem executou os testes.");
            table.string("owner").comment("Responsável da RDM.");
            table.string("owner_email").nullable().comment("E-mail do responsável da RDM.");
            table
                .string("change_type")
                .comment("Tipo de mudança: normal, emergency (emergencial) ou standard (padrão).");
            table
                .text("reasons")
                .comment("Motivos (JSON): corrective, improvement, update, implementation.");
            table.text("justification").comment("Necessidade da mudança.");
            table
                .text("configuration_items")
                .comment("Itens de Configuração (ICs) impactados.");
            table.text("solution").comment("Solução.");
            table
                .text("risks")
                .comment("Riscos previstos (JSON): risco, impacto, probabilidade, criticidade, mitigação.");
            table
                .text("schedule")
                .comment("Cronograma (JSON): atividade, horário, executantes, contato.");
            table
                .text("validation_plan")
                .comment("Plano de validação (JSON): cenário, resultado esperado, OK.");
            table
                .text("communication_plan")
                .comment("Plano de comunicação (JSON): público, canal, responsável.");
            table
                .text("execution_evidence")
                .nullable()
                .comment("Evidências de execução da mudança.");
            table
                .string("ccm_decision")
                .nullable()
                .comment("Decisão do CCM: approved (aprovada) ou rejected (rejeitada); nula enquanto pendente.");
            table
                .string("ccm_decided_by")
                .nullable()
                .comment("Quem registrou a decisão do CCM.");
            table.text("ccm_notes").nullable().comment("Ressalvas do CCM.");
            table
                .big_integer("version")
                .comment("Versão para controle de concorrência otimista.");
            table.timestamps();
        })
        .await?;

    // Sem chave estrangeira para `gmuds`: a auditoria sobrevive à remoção da GMUD.
    tx.schema()
        .create("gmud_audit_logs", |table| {
            table.comment("Auditoria das GMUDs: um registro por criação, edição, decisão do CCM ou remoção.");
            table.id();
            table.uuid("gmud_id").comment("Id da GMUD auditada.");
            table.string("number").comment("Número da GMUD no momento da operação.");
            table
                .string("operation")
                .length(20)
                .comment("Operação: created, updated, decided ou deleted.");
            table
                .big_integer("version")
                .comment("Versão da GMUD após a operação (na remoção, a versão removida).");
            table
                .string("db_user")
                .default(db::raw!("current_user"))
                .comment("Usuário do banco que executou a operação.");
            table
                .timestamp("performed_at")
                .default(db::raw!("(clock_timestamp() at time zone 'utc')"))
                .comment("Momento da operação, em UTC.");
            table.index(["gmud_id", "id"]);
        })
        .await?;

    Ok(())
}
