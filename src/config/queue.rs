use laravel::config::queue::Queue;
use laravel::config::{self, Env};

/// A fila usa o banco (`QUEUE_CONNECTION=database`, tabela `jobs`): sem Redis.
#[config::section]
fn queue(env: &Env) -> Queue {
    Queue::from_env(env)
}
