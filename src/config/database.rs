use laravel::config::database::Database;
use laravel::config::{self, Env};

/// Todas as tabelas do projeto, inclusive as do framework, ficam no schema `itgovernance`. Cada
/// conexão garante o schema (os bancos de teste são criados vazios) e o põe como `search_path`,
/// então migrations, `migrate:fresh` e consultas usam só ele.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    let name = database.default.clone();
    if let Some(connection) = database.connections.remove(&name) {
        let connection = connection
            .initialize("CREATE SCHEMA IF NOT EXISTS itgovernance")
            .initialize("SET search_path TO itgovernance");
        database.add_connection(name, connection);
    }

    database
}
