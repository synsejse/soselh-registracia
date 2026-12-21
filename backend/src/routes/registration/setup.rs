// Admin routes for configuring the event: fields of study, sessions (turnuses),
// clearing registrations for a new year and changing the admin password.

use chrono::{NaiveDate, NaiveTime};
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use rocket::State;
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket_db_pools::Connection;
use rocket_db_pools::diesel::prelude::*;

use super::{ApiResult, api_error, db_error, registration_counts};
use crate::AppState;
use crate::auth::{Admin, PASSWORD_SETTING, current_password_hash};
use crate::db::RegistrationDB;
use crate::models::{
    AdminSessionInfo, ChangePasswordRequest, FieldRequest, Session, SessionChanges, SessionInfo,
    SessionRequest, StudyField, StudyFieldChanges,
};
use crate::schema::{admin_sessions, fields, registrations, sessions, settings};

const MAX_FIELD_CODE_LEN: usize = 20;
const MAX_FIELD_NAME_LEN: usize = 100;
const MIN_PASSWORD_LEN: usize = 8;

// ---------------------------------------------------------------------------
// Fields (odbory)
// ---------------------------------------------------------------------------

fn validate_field(req: &FieldRequest) -> ApiResult<StudyFieldChanges> {
    let code = req.code.trim().to_string();
    let name = req.name.trim().to_string();

    if code.is_empty() || name.is_empty() {
        return Err(api_error(
            Status::BadRequest,
            "Skratka aj názov odboru sú povinné.",
        ));
    }
    if code.chars().count() > MAX_FIELD_CODE_LEN {
        return Err(api_error(
            Status::BadRequest,
            format!(
                "Skratka odboru môže mať najviac {} znakov.",
                MAX_FIELD_CODE_LEN
            ),
        ));
    }
    if name.chars().count() > MAX_FIELD_NAME_LEN {
        return Err(api_error(
            Status::BadRequest,
            format!(
                "Názov odboru môže mať najviac {} znakov.",
                MAX_FIELD_NAME_LEN
            ),
        ));
    }
    Ok(StudyFieldChanges { code, name })
}

fn field_write_error(e: DieselError) -> super::ApiError {
    match e {
        DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
            api_error(Status::Conflict, "Odbor s touto skratkou už existuje.")
        }
        e => db_error("Error saving field")(e),
    }
}

#[get("/admin/fields")]
pub async fn list_fields(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
) -> ApiResult<Json<Vec<StudyField>>> {
    let all = fields::table
        .select(StudyField::as_select())
        .order(fields::code)
        .load(&mut db)
        .await
        .map_err(db_error("Error loading fields"))?;
    Ok(Json(all))
}

#[post("/admin/fields", format = "json", data = "<req>")]
pub async fn create_field(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    req: Json<FieldRequest>,
) -> ApiResult<Status> {
    let changes = validate_field(&req)?;
    diesel::insert_into(fields::table)
        .values(&changes)
        .execute(&mut db)
        .await
        .map_err(field_write_error)?;
    Ok(Status::Created)
}

#[put("/admin/fields/<id>", format = "json", data = "<req>")]
pub async fn update_field(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
    req: Json<FieldRequest>,
) -> ApiResult<Status> {
    let changes = validate_field(&req)?;
    let exists = fields::table
        .find(id)
        .count()
        .get_result::<i64>(&mut db)
        .await
        .map_err(db_error("Error loading field"))?;
    if exists == 0 {
        return Err(api_error(Status::NotFound, "Odbor neexistuje."));
    }
    diesel::update(fields::table.find(id))
        .set(&changes)
        .execute(&mut db)
        .await
        .map_err(field_write_error)?;
    Ok(Status::Ok)
}

#[delete("/admin/fields/<id>")]
pub async fn delete_field(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
) -> ApiResult<Status> {
    let used_by = sessions::table
        .filter(sessions::field_id.eq(id))
        .count()
        .get_result::<i64>(&mut db)
        .await
        .map_err(db_error("Error counting sessions"))?;
    if used_by > 0 {
        return Err(api_error(
            Status::Conflict,
            format!(
                "Odbor sa používa v {} termínoch. Najprv zmažte tieto termíny.",
                used_by
            ),
        ));
    }
    diesel::delete(fields::table.find(id))
        .execute(&mut db)
        .await
        .map_err(db_error("Error deleting field"))?;
    Ok(Status::Ok)
}

// ---------------------------------------------------------------------------
// Sessions (termíny / turnusy)
// ---------------------------------------------------------------------------

fn parse_time(value: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(value, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(value, "%H:%M:%S"))
        .ok()
}

async fn validate_session(
    db: &mut Connection<RegistrationDB>,
    req: &SessionRequest,
) -> ApiResult<SessionChanges> {
    let session_date = NaiveDate::parse_from_str(&req.session_date, "%Y-%m-%d")
        .map_err(|_| api_error(Status::BadRequest, "Neplatný dátum."))?;
    let start_time = parse_time(&req.start_time)
        .ok_or_else(|| api_error(Status::BadRequest, "Neplatný čas začiatku."))?;
    let end_time = parse_time(&req.end_time)
        .ok_or_else(|| api_error(Status::BadRequest, "Neplatný čas konca."))?;

    if end_time <= start_time {
        return Err(api_error(
            Status::BadRequest,
            "Koniec musí byť neskôr ako začiatok.",
        ));
    }
    if !(1..=99).contains(&req.turnus) {
        return Err(api_error(
            Status::BadRequest,
            "Turnus musí byť číslo od 1 do 99.",
        ));
    }
    if !(1..=10_000).contains(&req.max_capacity) {
        return Err(api_error(Status::BadRequest, "Kapacita musí byť aspoň 1."));
    }

    let field_exists = fields::table
        .find(req.field_id)
        .count()
        .get_result::<i64>(db)
        .await
        .map_err(db_error("Error loading field"))?;
    if field_exists == 0 {
        return Err(api_error(Status::BadRequest, "Vybraný odbor neexistuje."));
    }

    Ok(SessionChanges {
        field_id: req.field_id,
        session_date,
        start_time,
        end_time,
        max_capacity: req.max_capacity,
        turnus: req.turnus,
    })
}

#[get("/admin/sessions")]
pub async fn list_sessions(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
) -> ApiResult<Json<Vec<AdminSessionInfo>>> {
    let all = sessions::table
        .inner_join(fields::table)
        .select((Session::as_select(), StudyField::as_select()))
        .order((
            sessions::turnus,
            sessions::session_date,
            sessions::start_time,
        ))
        .load::<(Session, StudyField)>(&mut db)
        .await
        .map_err(db_error("Error loading sessions"))?;

    let counts = registration_counts(&mut db)
        .await
        .map_err(db_error("Error counting registrations"))?;

    Ok(Json(
        all.iter()
            .map(|(session, field)| {
                let c = counts.get(&session.id).copied().unwrap_or_default();
                AdminSessionInfo {
                    session: SessionInfo::new(session, field),
                    confirmed_count: c.confirmed,
                    pending_count: c.pending,
                }
            })
            .collect(),
    ))
}

#[post("/admin/sessions", format = "json", data = "<req>")]
pub async fn create_session(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    req: Json<SessionRequest>,
) -> ApiResult<Status> {
    let changes = validate_session(&mut db, &req).await?;
    diesel::insert_into(sessions::table)
        .values(&changes)
        .execute(&mut db)
        .await
        .map_err(db_error("Error creating session"))?;
    Ok(Status::Created)
}

#[put("/admin/sessions/<id>", format = "json", data = "<req>")]
pub async fn update_session(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
    req: Json<SessionRequest>,
) -> ApiResult<Status> {
    let changes = validate_session(&mut db, &req).await?;
    let exists = sessions::table
        .find(id)
        .count()
        .get_result::<i64>(&mut db)
        .await
        .map_err(db_error("Error loading session"))?;
    if exists == 0 {
        return Err(api_error(Status::NotFound, "Termín neexistuje."));
    }
    diesel::update(sessions::table.find(id))
        .set(&changes)
        .execute(&mut db)
        .await
        .map_err(db_error("Error updating session"))?;
    Ok(Status::Ok)
}

#[delete("/admin/sessions/<id>")]
pub async fn delete_session(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
) -> ApiResult<Status> {
    let registered = registrations::table
        .filter(registrations::session_id.eq(id))
        .count()
        .get_result::<i64>(&mut db)
        .await
        .map_err(db_error("Error counting registrations"))?;
    if registered > 0 {
        return Err(api_error(
            Status::Conflict,
            format!(
                "Na tento termín je prihlásených {} žiakov. Najprv zmažte ich prihlášky.",
                registered
            ),
        ));
    }
    diesel::delete(sessions::table.find(id))
        .execute(&mut db)
        .await
        .map_err(db_error("Error deleting session"))?;
    Ok(Status::Ok)
}

// ---------------------------------------------------------------------------
// New school year: remove all registrations
// ---------------------------------------------------------------------------

#[delete("/admin/registrations")]
pub async fn delete_all_registrations(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
) -> ApiResult<Json<usize>> {
    let deleted = diesel::delete(registrations::table)
        .execute(&mut db)
        .await
        .map_err(db_error("Error deleting registrations"))?;
    Ok(Json(deleted))
}

// ---------------------------------------------------------------------------
// Admin password
// ---------------------------------------------------------------------------

#[post("/admin/password", format = "json", data = "<req>")]
pub async fn change_password(
    admin: Admin,
    mut db: Connection<RegistrationDB>,
    state: &State<AppState>,
    req: Json<ChangePasswordRequest>,
) -> ApiResult<Status> {
    let current_hash = current_password_hash(&mut db, &state.admin_password_hash)
        .await
        .map_err(db_error("Error loading admin password"))?;

    if !bcrypt::verify(&req.current_password, &current_hash).unwrap_or(false) {
        return Err(api_error(
            Status::Forbidden,
            "Súčasné heslo nie je správne.",
        ));
    }
    if req.new_password.chars().count() < MIN_PASSWORD_LEN {
        return Err(api_error(
            Status::BadRequest,
            format!("Nové heslo musí mať aspoň {} znakov.", MIN_PASSWORD_LEN),
        ));
    }

    let new_password = req.new_password.clone();
    let new_hash = rocket::tokio::task::spawn_blocking(move || {
        bcrypt::hash(new_password, bcrypt::DEFAULT_COST)
    })
    .await
    .map_err(|_| api_error(Status::InternalServerError, "Nepodarilo sa zmeniť heslo."))?
    .map_err(|_| api_error(Status::InternalServerError, "Nepodarilo sa zmeniť heslo."))?;

    diesel::replace_into(settings::table)
        .values((
            settings::key_name.eq(PASSWORD_SETTING),
            settings::value.eq(new_hash),
        ))
        .execute(&mut db)
        .await
        .map_err(db_error("Error saving admin password"))?;

    // Log out every other browser that was logged in with the old password
    diesel::delete(admin_sessions::table.filter(admin_sessions::session_token.ne(&admin.token)))
        .execute(&mut db)
        .await
        .ok();

    Ok(Status::Ok)
}
