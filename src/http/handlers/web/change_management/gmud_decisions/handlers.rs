use application::change_management::DecideGmudCommand;
use laravel::inertia::{self, Page as InertiaPage, props};
use laravel::prelude::*;
use uuid::Uuid;

use crate::http::actor::anonymous;
use crate::http::errors::OrHttp;
use crate::http::handlers::web::change_management::gmuds::handlers as gmuds;
use crate::use_cases;

/// A decisão do CCM sobre uma GMUD.
#[laravel::input]
// Qualquer um: o app ainda não tem login.
#[validate(anyone)]
pub struct GmudDecision {
    /// `approved` ou `rejected`.
    #[validate(required, max_length(255))]
    pub decision: String,
    /// Quem registra a decisão.
    #[validate(required, max_length(255))]
    pub decided_by: String,
    /// Ressalvas do CCM.
    pub notes: Option<String>,
    /// A versão que o cliente viu por último; omita para não verificar.
    pub expected_version: Option<u64>,
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<InertiaPage> {
    let (gmud, history) = gmuds::gmud_with_history(id).await?;

    Ok(inertia::render(
        "ChangeManagement/Gmuds/Decision",
        props! { gmud, history },
    ))
}

pub async fn update(Params(id): Params<Uuid>, Valid(input): Valid<GmudDecision>) -> laravel::Result<Redirect> {
    let gmud = use_cases::change_management::decide_gmud()
        .execute(
            &anonymous(),
            DecideGmudCommand {
                id,
                decision: input.decision,
                decided_by: input.decided_by,
                notes: input.notes,
                expected_version: input.expected_version,
            },
        )
        .await
        .or_http()?;

    let decision = if gmud.ccm_decision.as_deref() == Some("approved") {
        "aprovada"
    } else {
        "rejeitada"
    };
    inertia::flash("toast", format!("{} {decision} pelo CCM.", gmud.number))?;

    Ok(redirect!(gmuds::index))
}
