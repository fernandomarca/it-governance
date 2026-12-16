//! Behaviour every adapter must share with the fakes, so tests against fakes stay truthful.
//! Each check expects an empty store.

use domain::identity::{Email, PasswordHash, Role, User, UserId, UserName};
use uuid::Uuid;

use crate::ApplicationError;
use crate::identity::ListUsersQuery;
use crate::identity::ports::{UserQueries, UserRepository};

fn new_user(id: u128, name: &str, email: &str) -> User {
    User::register(
        UserId::new(Uuid::from_u128(id)),
        UserName::parse(name).unwrap(),
        Email::parse(email).unwrap(),
        PasswordHash::new("contract-hash".into()),
        Role::Admin,
        UserId::new(Uuid::from_u128(0xFF)),
    )
}

pub async fn user_repository_contract(users: &impl UserRepository) {
    let email = Email::parse("contract@example.com").unwrap();
    assert!(
        !users.email_exists(&email).await.unwrap(),
        "an empty store has no emails"
    );

    let user = new_user(0xC1, "Contract User", "contract@example.com");
    users.add(&user).await.unwrap();

    assert!(users.email_exists(&email).await.unwrap(), "an added email exists");
    let found = users
        .find(user.id())
        .await
        .unwrap()
        .expect("an added user can be found by its own id");
    assert_eq!(found.name().as_str(), "Contract User");
    assert_eq!(found.email().as_str(), "contract@example.com");
    assert_eq!(
        found.password().as_str(),
        "contract-hash",
        "the hash is stored as given"
    );
    assert_eq!(found.role(), Role::Admin, "the role is stored");

    assert_eq!(found.version(), 1, "a new user is stored at version 1");

    let mut changed = users.find(user.id()).await.unwrap().unwrap();
    changed
        .update(
            UserName::parse("Changed Name").unwrap(),
            Email::parse("changed@example.com").unwrap(),
            Role::Member,
            UserId::new(Uuid::from_u128(0xFF)),
        )
        .unwrap();
    assert_eq!(users.save(&changed).await.unwrap(), 2, "saving bumps the version");
    let reloaded = users.find(user.id()).await.unwrap().unwrap();
    assert_eq!(
        (
            reloaded.name().as_str(),
            reloaded.email().as_str(),
            reloaded.role(),
            reloaded.version()
        ),
        ("Changed Name", "changed@example.com", Role::Member, 2),
        "the change is stored"
    );
    assert!(
        matches!(users.save(&found).await, Err(ApplicationError::Conflict)),
        "a save based on version 1 loses to version 2"
    );
    assert_eq!(
        users.find(user.id()).await.unwrap().unwrap().name().as_str(),
        "Changed Name"
    );

    users.remove(&reloaded).await.unwrap();
    assert!(users.find(user.id()).await.unwrap().is_none(), "a removed user is gone");
    assert!(
        matches!(users.save(&reloaded).await, Err(ApplicationError::NotFound)),
        "saving a removed user finds nothing"
    );
    assert!(
        !users
            .email_exists(&Email::parse("changed@example.com").unwrap())
            .await
            .unwrap(),
        "a removed email is free again"
    );
}

pub async fn user_queries_contract(users: &impl UserRepository, queries: &impl UserQueries) {
    for (id, name, email) in [
        (0xD1, "Jane Doe", "jane@example.com"),
        (0xD2, "John Smith", "john@example.org"),
        (0xD3, "Alice Brown", "alice@example.com"),
    ] {
        users.add(&new_user(id, name, email)).await.unwrap();
    }

    let search = |term: Option<&str>, page, per_page| ListUsersQuery {
        search: term.map(str::to_owned),
        page,
        per_page,
    };

    let by_name = queries.search(&search(Some("DOE"), 1, 10)).await.unwrap();
    assert_eq!(by_name.total, 1, "search ignores case");
    assert_eq!(by_name.items[0].name, "Jane Doe");
    assert_eq!(by_name.items[0].role, "admin");

    let by_email = queries.search(&search(Some("example.org"), 1, 10)).await.unwrap();
    assert_eq!(by_email.items[0].name, "John Smith", "search matches emails");

    let second = queries.search(&search(None, 2, 2)).await.unwrap();
    assert_eq!(second.total, 3);
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.items[0].name, "John Smith", "results are ordered by name");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryUsers;

    #[tokio::test]
    async fn the_in_memory_users_honour_the_contracts() {
        user_repository_contract(&InMemoryUsers::default()).await;

        let users = InMemoryUsers::default();
        user_queries_contract(&users, &users).await;
    }
}
