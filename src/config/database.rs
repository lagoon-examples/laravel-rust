use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection("postgres", ConnectionConfig::new(default_url(env)))
        .apply_env(env);

    database
}

// Lagoon passes POSTGRES_* for a DBaaS database, and nothing for a postgres-single one.
fn default_url(env: &Env) -> String {
    if env.get::<String>("LAGOON_ENVIRONMENT").is_none() {
        return "postgres://postgres@127.0.0.1/laravel".to_owned();
    }
    let var = |name: &str, default: &str| env.get::<String>(name).unwrap_or_else(|| default.to_owned());
    format!(
        "postgres://{}:{}@{}:{}/{}",
        var("POSTGRES_USERNAME", "lagoon"),
        var("POSTGRES_PASSWORD", "lagoon"),
        var("POSTGRES_HOST", "postgres"),
        var("POSTGRES_PORT", "5432"),
        var("POSTGRES_DATABASE", "lagoon"),
    )
}
