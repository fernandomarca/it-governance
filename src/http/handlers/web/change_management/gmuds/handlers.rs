use application::change_management::{
    DeleteGmudCommand, GetGmudQuery, GmudHistoryEntry, GmudOutput, ListGmudHistoryQuery, ListGmudsQuery,
};
use laravel::inertia::{self, Page as InertiaPage, props};
use laravel::pagination;
use laravel::prelude::*;
use uuid::Uuid;

use crate::http::actor::anonymous;
use crate::http::errors::OrHttp;
use crate::http::handlers::api::change_management::gmuds::handlers::{ChangedGmud, NewGmud};
use crate::http::pagination::to_paginator;
use crate::use_cases;

const PER_PAGE: u64 = 15;

pub async fn index() -> laravel::Result<InertiaPage> {
    let page = use_cases::change_management::list_gmuds()
        .execute(
            &anonymous(),
            ListGmudsQuery {
                page: pagination::current_page(),
                per_page: PER_PAGE,
            },
        )
        .await
        .or_http()?;
    let gmuds = to_paginator(page);

    Ok(inertia::render("ChangeManagement/Gmuds/Index", props! { gmuds }))
}

pub async fn create() -> InertiaPage {
    inertia::render("ChangeManagement/Gmuds/Create", props! {})
}

pub async fn store(Valid(input): Valid<NewGmud>) -> laravel::Result<Redirect> {
    let gmud = use_cases::change_management::create_gmud()
        .execute(&anonymous(), input.into_command())
        .await
        .or_http()?;

    inertia::flash("toast", format!("{} criada. Aguardando decisão do CCM.", gmud.number))?;

    Ok(redirect!(index))
}

/// A GMUD completa, só para leitura, com a auditoria.
pub async fn show(Params(id): Params<Uuid>) -> laravel::Result<InertiaPage> {
    let (gmud, history) = gmud_with_history(id).await?;

    Ok(inertia::render("ChangeManagement/Gmuds/Show", props! { gmud, history }))
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<InertiaPage> {
    let (gmud, history) = gmud_with_history(id).await?;

    Ok(inertia::render("ChangeManagement/Gmuds/Edit", props! { gmud, history }))
}

/// A GMUD e a sua auditoria, para as telas de visualização, edição e decisão do CCM.
pub(crate) async fn gmud_with_history(id: Uuid) -> laravel::Result<(GmudOutput, Vec<GmudHistoryEntry>)> {
    let gmud = use_cases::change_management::get_gmud()
        .execute(&anonymous(), GetGmudQuery { id })
        .await
        .or_http()?;
    let history = use_cases::change_management::list_gmud_history()
        .execute(&anonymous(), ListGmudHistoryQuery { id })
        .await
        .or_http()?
        .entries;

    Ok((gmud, history))
}

pub async fn update(Params(id): Params<Uuid>, Valid(input): Valid<ChangedGmud>) -> laravel::Result<Redirect> {
    let gmud = use_cases::change_management::update_gmud()
        .execute(&anonymous(), input.into_command(id))
        .await
        .or_http()?;

    inertia::flash("toast", format!("{} atualizada.", gmud.number))?;

    Ok(redirect!(index))
}

pub async fn destroy(Params(id): Params<Uuid>) -> laravel::Result<Redirect> {
    use_cases::change_management::delete_gmud()
        .execute(
            &anonymous(),
            DeleteGmudCommand {
                id,
                expected_version: None,
            },
        )
        .await
        .or_http()?;

    inertia::flash("toast", "GMUD removida.")?;

    Ok(redirect!(index))
}
