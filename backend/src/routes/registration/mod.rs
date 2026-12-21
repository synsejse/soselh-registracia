pub mod admin;
pub mod client;
pub mod setup;

use std::collections::HashMap;

use rocket::http::Status;
use rocket::serde::json::Json;
use rocket_db_pools::Connection;
use rocket_db_pools::diesel::prelude::*;

use crate::db::RegistrationDB;
use crate::models::ErrorBody;
use crate::schema::registrations;

/// Error response with a message the frontend can show to the user as-is
pub type ApiError = (Status, Json<ErrorBody>);
pub type ApiResult<T> = Result<T, ApiError>;

pub fn api_error(status: Status, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(ErrorBody {
            error: message.into(),
        }),
    )
}

/// Logs a database error and turns it into a generic 500 response
pub fn db_error(context: &'static str) -> impl FnOnce(diesel::result::Error) -> ApiError {
    move |e| {
        eprintln!("{}: {}", context, e);
        api_error(Status::InternalServerError, "Chyba databázy")
    }
}

#[derive(Default, Clone, Copy)]
pub struct RegistrationCounts {
    pub confirmed: i64,
    pub pending: i64,
}

/// Number of confirmed and pending registrations for every session that has any
pub async fn registration_counts(
    db: &mut Connection<RegistrationDB>,
) -> QueryResult<HashMap<i32, RegistrationCounts>> {
    let rows: Vec<(i32, bool, i64)> = registrations::table
        .group_by((registrations::session_id, registrations::confirmed))
        .select((
            registrations::session_id,
            registrations::confirmed,
            diesel::dsl::count_star(),
        ))
        .load(db)
        .await?;

    let mut counts: HashMap<i32, RegistrationCounts> = HashMap::new();
    for (session_id, confirmed, count) in rows {
        let entry = counts.entry(session_id).or_default();
        if confirmed {
            entry.confirmed += count;
        } else {
            entry.pending += count;
        }
    }
    Ok(counts)
}
