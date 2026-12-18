use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// `postgres` serves requests as `saas_bar_app`, which row level security always applies to.
/// `migrator` connects as `saas_bar_owner`, which owns the tables: only migrations and seeders
/// use it (`migrate --database migrator`).
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://saas_bar_app@127.0.0.1/laravel"),
        )
        .apply_env(env);

    database.add_connection(
        "migrator",
        ConnectionConfig::new(
            env.get::<String>("DB_MIGRATION_URL")
                .or_else(|| env.get("DATABASE_URL"))
                .unwrap_or_default(),
        ),
    );

    database
}
