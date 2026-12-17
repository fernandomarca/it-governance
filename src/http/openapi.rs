//! The OpenAPI document for the `/api` routes, served by `handlers::api_spec` and
//! `handlers::api_docs`. Every `/api` route must appear in it (`tests/openapi.rs`): the edge's
//! own operations are here, and each resource describes its own in an `Api` next to its
//! handlers (`handlers::api::<context>::<resource>::Api`).

use std::collections::BTreeMap;

use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use crate::http::handlers::api;

/// The whole `/api` document: the edge's operations, then each resource's (`http::registry`).
pub fn document() -> utoipa::openapi::OpenApi {
    crate::http::registry::merge_api_docs(ApiDoc::openapi())
}

/// The operations that belong to no bounded context. Sem autenticação por enquanto: ela virá de
/// um Keycloak à parte.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "IT Governance API",
        description = "GMUDs (requisições de mudança). Sem autenticação por enquanto."
    ),
    paths(api::version::show)
)]
pub struct ApiDoc;

/// The framework's paginator, as it serializes to JSON.
#[derive(Serialize, ToSchema)]
pub struct PaginatedResponse<T: ToSchema> {
    pub data: Vec<T>,
    pub current_page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
    pub from: Option<u64>,
    pub to: Option<u64>,
    pub path: String,
    pub first_page_url: String,
    pub last_page_url: String,
    pub prev_page_url: Option<String>,
    pub next_page_url: Option<String>,
    pub links: Vec<PaginationLink>,
}

#[derive(Serialize, ToSchema)]
pub struct PaginationLink {
    pub url: Option<String>,
    /// May contain HTML entities, such as `&laquo; Previous`.
    pub label: String,
    pub page: Option<u64>,
    pub active: bool,
}

/// A use case error that is not about one input field (`403`, `404`, `409`). `code` is stable
/// across releases, such as `conflict.stale_version`; `message` is for humans.
#[derive(Serialize, ToSchema)]
pub struct CodedErrorResponse {
    pub message: String,
    pub code: String,
}

/// The framework's `422 Unprocessable Content` body.
#[derive(Serialize, ToSchema)]
pub struct ValidationErrorResponse {
    pub message: String,
    pub errors: BTreeMap<String, Vec<String>>,
}
