mod app;
mod auth;
mod config;
mod locale;
pub mod models;
pub mod posts;
mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;
mod uploads;

pub use app::{configure, create};
