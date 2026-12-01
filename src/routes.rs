use laravel::auth::Authenticate;
use laravel::prelude::*;
use laravel::routing::Resource;

use crate::{auth::ApiTokens, locale, posts, uploads};

pub fn web(route: &mut Router) {
    route.get("/", async || Redirect::to("/posts"));
    route.get("/set-locale/{locale}", locale::switch);
    route.get("/storage/posts/{name}", uploads::serve);
    route.patch("/posts/{post}/feature", posts::web::feature);
    route.resource(
        "posts",
        Resource::new()
            .index(posts::web::index)
            .create(posts::web::create)
            .store(posts::web::store)
            .show(posts::web::show)
            .edit(posts::web::edit)
            .update(posts::web::update)
            .destroy(posts::web::destroy),
    );
}

pub fn api(route: &mut Router) {
    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.resource(
            "posts",
            Resource::new()
                .index(posts::api::index)
                .store(posts::api::store)
                .show(posts::api::show)
                .update(posts::api::update)
                .destroy(posts::api::destroy),
        );
    });
}
