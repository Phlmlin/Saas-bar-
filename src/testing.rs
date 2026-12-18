use laravel::Application;
use laravel::db;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            // The table owner builds each test database; every test then runs as the runtime role.
            ("DB_CONNECTION", "migrator"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
        .seed(runtime_role)
}

/// Switches the test's transaction to `saas_bar_app`, so row level security applies to every query
/// as it does in production. Fixtures that need the whole database go through [`as_owner`].
pub async fn runtime_role() -> laravel::Result<()> {
    db::query!("SET LOCAL ROLE saas_bar_app").statement().await?;
    Ok(())
}

/// Runs `work` as the table owner, which row level security doesn't apply to, then switches back
/// to the runtime role if the test was running as it.
pub async fn as_owner<T>(work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    let restricted = db::query!("SELECT current_user = 'saas_bar_app'")
        .scalar::<bool>()
        .await?
        == Some(true);
    if !restricted {
        return work().await;
    }

    db::query!("RESET ROLE").statement().await?;
    let result = work().await;
    runtime_role().await?;
    result
}
