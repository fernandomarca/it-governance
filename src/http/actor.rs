use application::Actor;
use infrastructure::identity::UserModel;
use uuid::Uuid;

/// The use cases' view of the signed-in user.
pub fn actor(user: &UserModel) -> Actor {
    Actor {
        id: user.id,
        is_admin: user.is_admin(),
    }
}

/// Whoever uses the pages that need no sign-in yet (the GMUD form): the nil id, no admin rights.
pub fn anonymous() -> Actor {
    Actor {
        id: Uuid::nil(),
        is_admin: false,
    }
}
