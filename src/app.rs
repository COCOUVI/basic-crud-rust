use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::LimitUploads;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_middleware(|middleware, _| {
            middleware.append(LimitUploads::megabytes(6));
        })
        .with_routing(|routing, _| {
            routing.web(crate::routes::web).api(crate::routes::api).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
