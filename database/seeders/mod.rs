use laravel::db::seeder;
use laravel::model::create;

use infrastructure::identity::UserModel;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    UserModel::factory().count(35).create().await?;

    create!(UserModel::factory().admin() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
