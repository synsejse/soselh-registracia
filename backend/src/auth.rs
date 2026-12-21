// Admin authentication: request guard for admin-only routes

use rocket::http::Status;
use rocket::request::{FromRequest, Outcome, Request};
use rocket_db_pools::Connection;
use rocket_db_pools::diesel::prelude::*;

use crate::db::RegistrationDB;
use crate::schema::admin_sessions;

pub const AUTH_COOKIE: &str = "admin_auth";

/// Request guard: succeeds only for a request carrying a valid, unexpired admin session cookie.
pub struct Admin;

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
            Outcome::Success(Admin)
        } else {
            Outcome::Error((Status::Unauthorized, ()))
        }
    }
}
