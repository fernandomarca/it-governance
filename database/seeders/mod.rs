use laravel::db::seeder;

/// Sem dados de exemplo por enquanto.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
