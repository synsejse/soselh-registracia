// Routes module - organizes all HTTP route handlers

pub mod registration;

use rocket::Request;
use rocket::fs::NamedFile;
use rocket::http::Status;
use rocket::serde::json::Json;
use std::path::Path;

use crate::config::AppConfig;
use crate::models::ErrorBody;

/// 404 error handler - serves the custom 404.html page from the configured static dir
#[catch(404)]
pub async fn not_found(req: &Request<'_>) -> Option<NamedFile> {
    let config = req.rocket().state::<AppConfig>()?;
    NamedFile::open(Path::new(&config.static_dir).join("404.html"))
        .await
        .ok()
}

/// 401 error handler. Returning a bare `Status` from a catcher makes Rocket
/// treat the catcher as failed and answer 500, so return a body instead.
#[catch(401)]
pub fn unauthorized() -> (Status, Json<ErrorBody>) {
    (
        Status::Unauthorized,
        Json(ErrorBody {
            error: "Nie ste prihlásený.".to_string(),
        }),
    )
}
