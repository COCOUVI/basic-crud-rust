use laravel::auth::RequestGuard;
use laravel::console::command;
use laravel::http::Request;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::models::User;

#[laravel::container::singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token().filter(|token| token.len() <= 128) else {
            return Ok(None);
        };
        User::query()
            .filter(User::api_token.eq(token_digest(token)))
            .first()
            .await
    }
}

fn token_digest(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

#[command("api:token", about = "Issue or rotate a bearer token for a local CRUD API user")]
async fn issue(email: String) -> laravel::Result<()> {
    let email = email.trim().to_ascii_lowercase();
    if email.len() > 254
        || !email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && domain.contains('.') && !email.chars().any(char::is_whitespace)
        })
    {
        return Err(laravel::abort_with(422, "Enter a valid email address."));
    }
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let digest = token_digest(&token);
    if let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? {
        user.update().api_token(digest).await?;
    } else {
        User::create()
            .name(&email)
            .email(email.clone())
            .password(Uuid::new_v4().to_string())
            .api_token(digest)
            .await?;
    }
    println!("{token}");
    Ok(())
}
