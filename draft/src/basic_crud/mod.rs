use laravel::prelude::*;

pub mod models;
mod actions;
mod filters;
mod handlers;
mod requests;

pub fn routes(route: &mut Router) {
    route.get("/", handlers::home);
    route.get("/posts", handlers::index);
    route.get("/posts/create", handlers::create);
    route.post("/posts", handlers::store);
    route.get("/posts/{post}", handlers::show);
    route.get("/posts/{post}/edit", handlers::edit);
    route.put("/posts/{post}", handlers::update);
    route.patch("/posts/{post}", handlers::update);
    route.delete("/posts/{post}", handlers::destroy);
    route.patch("/posts/{post}/feature", handlers::feature);
}
