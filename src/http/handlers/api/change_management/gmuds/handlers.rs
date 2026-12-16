use application::change_management::{
    CreateGmudCommand, DeleteGmudCommand, GetGmudQuery, GmudOutput, ListGmudsQuery, UpdateGmudCommand,
};
use infrastructure::identity::UserModel;
use laravel::http::{Created, NoContent};
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::http::actor::actor;
use crate::http::errors::OrHttp;
use crate::http::openapi::{CodedErrorResponse, ErrorResponse, PaginatedResponse, ValidationErrorResponse};
use crate::http::pagination::to_paginator;
use crate::use_cases;

const PER_PAGE: u64 = 15;

/// Uma GMUD nova. O número é atribuído pelo servidor e a decisão do CCM é registrada depois,
/// na tela de aprovação.
#[laravel::input]
// Qualquer um: o formulário ainda não tem login; a `/api` continua exigindo token na rota.
#[validate(anyone)]
#[derive(ToSchema)]
pub struct NewGmud {
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub title: String,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub ticket: String,
    /// Data no formato `2026-01-31`.
    #[validate(required, date)]
    #[schema(value_type = String, format = Date)]
    pub change_date: laravel::time::civil::Date,
    /// `HH:MM`, relógio de 24 horas.
    #[validate(required, max_length(255))]
    pub start_time: String,
    /// `HH:MM`, relógio de 24 horas.
    #[validate(required, max_length(255))]
    pub end_time: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub estimated_duration: Option<String>,
    #[validate(required)]
    pub impacted_areas: String,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub requester: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub business_approver: Option<String>,
    #[validate(required)]
    pub impacted_services: String,
    /// Falso quando omitido.
    #[serde(default)]
    pub tested_in_staging: bool,
    pub staging_evidence: Option<String>,
    pub tested_by: Option<String>,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub owner: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub owner_email: Option<String>,
    /// `normal`, `emergency` ou `standard`.
    #[validate(required, max_length(255))]
    pub change_type: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub reasons: String,
    #[validate(required)]
    pub justification: String,
    #[validate(required)]
    pub configuration_items: String,
    #[validate(required)]
    pub solution: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub risks: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub schedule: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub validation_plan: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub communication_plan: String,
    pub execution_evidence: Option<String>,
}

impl NewGmud {
    pub fn into_command(self) -> CreateGmudCommand {
        CreateGmudCommand {
            title: self.title,
            ticket: self.ticket,
            change_date: self.change_date,
            start_time: self.start_time,
            end_time: self.end_time,
            estimated_duration: self.estimated_duration,
            impacted_areas: self.impacted_areas,
            requester: self.requester,
            business_approver: self.business_approver,
            impacted_services: self.impacted_services,
            tested_in_staging: self.tested_in_staging,
            staging_evidence: self.staging_evidence,
            tested_by: self.tested_by,
            owner: self.owner,
            owner_email: self.owner_email,
            change_type: self.change_type,
            reasons: self.reasons,
            justification: self.justification,
            configuration_items: self.configuration_items,
            solution: self.solution,
            risks: self.risks,
            schedule: self.schedule,
            validation_plan: self.validation_plan,
            communication_plan: self.communication_plan,
            execution_evidence: self.execution_evidence,
        }
    }
}

/// Os novos valores da GMUD; número e decisão do CCM não mudam por aqui.
#[laravel::input]
// Qualquer um: o formulário ainda não tem login; a `/api` continua exigindo token na rota.
#[validate(anyone)]
#[derive(ToSchema)]
pub struct ChangedGmud {
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub title: String,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub ticket: String,
    /// Data no formato `2026-01-31`.
    #[validate(required, date)]
    #[schema(value_type = String, format = Date)]
    pub change_date: laravel::time::civil::Date,
    /// `HH:MM`, relógio de 24 horas.
    #[validate(required, max_length(255))]
    pub start_time: String,
    /// `HH:MM`, relógio de 24 horas.
    #[validate(required, max_length(255))]
    pub end_time: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub estimated_duration: Option<String>,
    #[validate(required)]
    pub impacted_areas: String,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub requester: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub business_approver: Option<String>,
    #[validate(required)]
    pub impacted_services: String,
    /// Falso quando omitido.
    #[serde(default)]
    pub tested_in_staging: bool,
    pub staging_evidence: Option<String>,
    pub tested_by: Option<String>,
    /// De 1 a 255 caracteres; espaços nas pontas são removidos.
    #[validate(required, max_length(255))]
    pub owner: String,
    /// Até 255 caracteres; espaços nas pontas são removidos.
    #[validate(max_length(255))]
    pub owner_email: Option<String>,
    /// `normal`, `emergency` ou `standard`.
    #[validate(required, max_length(255))]
    pub change_type: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub reasons: String,
    #[validate(required)]
    pub justification: String,
    #[validate(required)]
    pub configuration_items: String,
    #[validate(required)]
    pub solution: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub risks: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub schedule: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub validation_plan: String,
    /// JSON gerado pelo formulário, guardado como recebido.
    #[validate(required)]
    pub communication_plan: String,
    pub execution_evidence: Option<String>,
    /// A versão que o cliente viu por último; omita para não verificar.
    pub expected_version: Option<u64>,
}

impl ChangedGmud {
    pub fn into_command(self, id: Uuid) -> UpdateGmudCommand {
        UpdateGmudCommand {
            id,
            title: self.title,
            ticket: self.ticket,
            change_date: self.change_date,
            start_time: self.start_time,
            end_time: self.end_time,
            estimated_duration: self.estimated_duration,
            impacted_areas: self.impacted_areas,
            requester: self.requester,
            business_approver: self.business_approver,
            impacted_services: self.impacted_services,
            tested_in_staging: self.tested_in_staging,
            staging_evidence: self.staging_evidence,
            tested_by: self.tested_by,
            owner: self.owner,
            owner_email: self.owner_email,
            change_type: self.change_type,
            reasons: self.reasons,
            justification: self.justification,
            configuration_items: self.configuration_items,
            solution: self.solution,
            risks: self.risks,
            schedule: self.schedule,
            validation_plan: self.validation_plan,
            communication_plan: self.communication_plan,
            execution_evidence: self.execution_evidence,
            expected_version: self.expected_version,
        }
    }
}

#[laravel::query]
pub struct VersionCheck {
    /// A versão que o cliente viu por último; omita para não verificar.
    pub expected_version: Option<u64>,
}

/// List gmuds
///
/// Newest first, 15 per page.
#[utoipa::path(
    get,
    path = "/api/gmuds",
    operation_id = "gmuds.index",
    tag = "gmuds",
    security(("bearer" = [])),
    params(("page" = Option<u64>, Query, description = "Page number, from 1")),
    responses(
        (status = 200, description = "One page of gmuds", body = PaginatedResponse<GmudOutput>),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
    )
)]
pub async fn index(Authenticated(user): Authenticated<UserModel>) -> laravel::Result<Json<Paginator<GmudOutput>>> {
    let page = use_cases::change_management::list_gmuds()
        .execute(
            &actor(&user),
            ListGmudsQuery {
                page: pagination::current_page(),
                per_page: PER_PAGE,
            },
        )
        .await
        .or_http()?;

    Ok(Json(to_paginator(page)))
}

/// Create a gmud
#[utoipa::path(
    post,
    path = "/api/gmuds",
    operation_id = "gmuds.store",
    tag = "gmuds",
    security(("bearer" = [])),
    request_body = NewGmud,
    responses(
        (status = 201, description = "Created, at version 1", body = GmudOutput),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 422, description = "Invalid input", body = ValidationErrorResponse),
    )
)]
pub async fn store(
    Authenticated(user): Authenticated<UserModel>,
    Valid(input): Valid<NewGmud>,
) -> laravel::Result<Created<GmudOutput>> {
    let gmud = use_cases::change_management::create_gmud()
        .execute(&actor(&user), input.into_command())
        .await
        .or_http()?;

    Ok(Created(gmud))
}

/// Show a gmud
#[utoipa::path(
    get,
    path = "/api/gmuds/{gmud}",
    operation_id = "gmuds.show",
    tag = "gmuds",
    security(("bearer" = [])),
    params(("gmud" = Uuid, Path, description = "The gmud's id")),
    responses(
        (status = 200, description = "The gmud", body = GmudOutput),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 404, description = "No such gmud (`not_found`)", body = CodedErrorResponse),
    )
)]
pub async fn show(
    Authenticated(user): Authenticated<UserModel>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Json<GmudOutput>> {
    let gmud = use_cases::change_management::get_gmud()
        .execute(&actor(&user), GetGmudQuery { id })
        .await
        .or_http()?;

    Ok(Json(gmud))
}

/// Update a gmud
#[utoipa::path(
    put,
    path = "/api/gmuds/{gmud}",
    operation_id = "gmuds.update",
    tag = "gmuds",
    security(("bearer" = [])),
    params(("gmud" = Uuid, Path, description = "The gmud's id")),
    request_body = ChangedGmud,
    responses(
        (status = 200, description = "The gmud, at its new version", body = GmudOutput),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 404, description = "No such gmud (`not_found`)", body = CodedErrorResponse),
        (status = 409, description = "Stale `expected_version` (`conflict.stale_version`)", body = CodedErrorResponse),
        (status = 422, description = "Invalid input", body = ValidationErrorResponse),
    )
)]
pub async fn update(
    Authenticated(user): Authenticated<UserModel>,
    Params(id): Params<Uuid>,
    Valid(input): Valid<ChangedGmud>,
) -> laravel::Result<Json<GmudOutput>> {
    let gmud = use_cases::change_management::update_gmud()
        .execute(&actor(&user), input.into_command(id))
        .await
        .or_http()?;

    Ok(Json(gmud))
}

/// Delete a gmud
#[utoipa::path(
    delete,
    path = "/api/gmuds/{gmud}",
    operation_id = "gmuds.destroy",
    tag = "gmuds",
    security(("bearer" = [])),
    params(
        ("gmud" = Uuid, Path, description = "The gmud's id"),
        ("expected_version" = Option<u64>, Query, description = "The version the client last saw; omit to skip the check"),
    ),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 404, description = "No such gmud (`not_found`)", body = CodedErrorResponse),
        (status = 409, description = "Stale `expected_version` (`conflict.stale_version`)", body = CodedErrorResponse),
    )
)]
pub async fn destroy(
    Authenticated(user): Authenticated<UserModel>,
    Params(id): Params<Uuid>,
    Query(check): Query<VersionCheck>,
) -> laravel::Result<NoContent> {
    use_cases::change_management::delete_gmud()
        .execute(
            &actor(&user),
            DeleteGmudCommand {
                id,
                expected_version: check.expected_version,
            },
        )
        .await
        .or_http()?;

    Ok(NoContent)
}
