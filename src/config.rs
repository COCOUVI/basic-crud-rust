use laravel::config::{
    Env,
    database::{ConnectionConfig, Database},
};

#[laravel::config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc"),
        )
        .apply_env(env);
    database
}
