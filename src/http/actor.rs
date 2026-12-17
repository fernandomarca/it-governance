use application::Actor;
use uuid::Uuid;

/// Quem usa o sistema enquanto não há autenticação (ela virá de um Keycloak à parte): id nulo,
/// sem direitos de administrador.
pub fn anonymous() -> Actor {
    Actor {
        id: Uuid::nil(),
        is_admin: false,
    }
}
