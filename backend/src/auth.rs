// Admin authentication: request guard + password lookup

use rocket::http::Status;
use rocket::request::{FromRequest, Outcome, Request};
use rocket_db_pools::Connection;
use rocket_db_pools::diesel::prelude::*;

use crate::db::RegistrationDB;
use crate::schema::{admin_sessions, settings};

pub const AUTH_COOKIE: &str = "admin_auth";

/// Settings key under which a password set from the admin UI is stored.
/// When present it takes precedence over `admin_password_hash` from the config.
pub const PASSWORD_SETTING: &str = "admin_password_hash";

/// Request guard: succeeds only for a request carrying a valid, unexpired admin session cookie.
pub struct Admin {
    pub token: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for Admin {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let Some(token) = req
            .cookies()
            .get(AUTH_COOKIE)
            .map(|c| c.value().to_string())
        else {
            return Outcome::Error((Status::Unauthorized, ()));
        };

        let mut db = match req.guard::<Connection<RegistrationDB>>().await {
            Outcome::Success(db) => db,
            _ => return Outcome::Error((Status::ServiceUnavailable, ())),
        };

        let valid = admin_sessions::table
            .find(&token)
            .filter(admin_sessions::expires_at.gt(diesel::dsl::now.nullable()))
            .count()
            .get_result::<i64>(&mut db)
            .await
            .unwrap_or(0)
            > 0;

        if valid {
            Outcome::Success(Admin { token })
        } else {
            Outcome::Error((Status::Unauthorized, ()))
        }
    }
}

/// Returns the bcrypt hash the admin password is checked against:
/// the one stored in the database (set from the admin UI), or the config fallback.
pub async fn current_password_hash(
    db: &mut Connection<RegistrationDB>,
    config_hash: &str,
) -> QueryResult<String> {
    let stored = settings::table
        .find(PASSWORD_SETTING)
        .select(settings::value)
        .first::<String>(db)
        .await
        .optional()?;
    Ok(stored.unwrap_or_else(|| config_hash.to_string()))
}
