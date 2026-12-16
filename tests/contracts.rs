//! The framework adapters must behave like the in-memory fakes the core's tests rely on.

use application::ApplicationError;
use application::identity::ports::UserRepository;
use application::ports::UnitOfWork;
use application::testing::contract::{user_queries_contract, user_repository_contract};
use domain::identity::{Email, PasswordHash, Role, User, UserId, UserName};
use infrastructure::identity::{LaravelUserQueries, LaravelUserRepository};
use infrastructure::shared::LaravelUnitOfWork;
use laravel::testing::prelude::*;
use uuid::Uuid;

fn user(id: u128, email: &str) -> User {
    User::register(
        UserId::new(Uuid::from_u128(id)),
        UserName::parse("Rollback").unwrap(),
        Email::parse(email).unwrap(),
        PasswordHash::new("hash".into()),
        Role::Member,
        UserId::new(Uuid::from_u128(1)),
    )
}

#[laravel::test]
async fn the_laravel_user_repository_honours_the_contract(_app: Application) {
    user_repository_contract(&LaravelUserRepository).await;
}

#[laravel::test]
async fn the_laravel_user_queries_honour_the_contract(_app: Application) {
    user_queries_contract(&LaravelUserRepository, &LaravelUserQueries).await;
}

#[laravel::test]
async fn a_failed_unit_of_work_rolls_back_its_writes(app: Application) {
    let result: Result<(), _> = LaravelUnitOfWork
        .run(Box::pin(async {
            LaravelUserRepository.add(&user(0x10, "rollback@example.test")).await?;
            Err(ApplicationError::EmailTaken)
        }))
        .await;

    assert!(
        matches!(result, Err(ApplicationError::EmailTaken)),
        "the work's own error is returned"
    );
    app.assert_database_missing("users", json!({ "email": "rollback@example.test" }))
        .await;
}

#[laravel::test]
async fn a_successful_unit_of_work_commits_its_writes(app: Application) {
    LaravelUnitOfWork
        .run(Box::pin(async {
            LaravelUserRepository.add(&user(0x11, "commit@example.test")).await?;
            Ok(())
        }))
        .await
        .unwrap();

    app.assert_database_has("users", json!({ "email": "commit@example.test" }))
        .await;
}
