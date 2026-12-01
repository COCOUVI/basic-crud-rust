use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("DB_CONNECTION", "sqlite"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        // SQLx 0.9.1's test URL round-trip rejects a colon in the in-memory filename
        // or Windows drive prefix. Use a unique, named memory database with a portable path.
        .with_env(
            "DATABASE_URL",
            format!("sqlite:////localhost/crud-tests-{}?mode=memory", uuid::Uuid::new_v4()),
        )
        .refresh_database()
}
