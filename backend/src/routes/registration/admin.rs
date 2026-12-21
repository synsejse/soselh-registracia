use bcrypt::verify;
use rocket::State;
use rocket::http::{ContentType, Cookie, CookieJar, SameSite, Status};
use rocket::serde::json::Json;
use rocket_db_pools::Connection;
use rocket_db_pools::diesel::prelude::*;
use rust_xlsxwriter::Workbook;
use std::sync::atomic::Ordering;
use uuid::Uuid;

use crate::AppState;
use crate::auth::{AUTH_COOKIE, Admin, current_password_hash};
use crate::config::AppConfig;
use crate::db::RegistrationDB;
use crate::models::{
    AdminLoginRequest, Registration, RegistrationResponse, Session, SessionInfo, StudyField,
};
use crate::schema::{admin_sessions, fields, registrations, sessions, settings};

// Admin login endpoint
#[post("/admin/login", format = "json", data = "<login>")]
pub async fn admin_login(
    mut db: Connection<RegistrationDB>,
    state: &State<AppState>,
    config: &State<AppConfig>,
    cookies: &CookieJar<'_>,
    login: Json<AdminLoginRequest>,
) -> Result<Status, Status> {
    let hash = current_password_hash(&mut db, &state.admin_password_hash)
        .await
        .map_err(|e| {
            eprintln!("Error loading admin password: {}", e);
            Status::InternalServerError
        })?;

    if !verify(&login.password, &hash).unwrap_or(false) {
        // Clear any existing invalid cookie
        cookies.remove(Cookie::from(AUTH_COOKIE));
        return Err(Status::Unauthorized);
    }

    // Drop expired sessions so the table does not grow forever
    diesel::delete(
        admin_sessions::table.filter(
            admin_sessions::expires_at
                .is_null()
                .or(admin_sessions::expires_at.le(diesel::dsl::now.nullable())),
        ),
    )
    .execute(&mut db)
    .await
    .ok();

    let token = Uuid::new_v4().to_string();
    // Expiry is computed by the database so it uses the same clock as the check in `Admin`
    diesel::sql_query(
        "INSERT INTO admin_sessions (session_token, expires_at) \
         VALUES (?, CURRENT_TIMESTAMP + INTERVAL ? HOUR)",
    )
    .bind::<diesel::sql_types::Varchar, _>(&token)
    .bind::<diesel::sql_types::Integer, _>(config.admin_session_hours as i32)
    .execute(&mut db)
    .await
    .map_err(|e| {
        eprintln!("Error creating admin session: {}", e);
        Status::InternalServerError
    })?;

    let mut cookie = Cookie::new(AUTH_COOKIE, token);
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);
    cookie.set_path("/");
    cookies.add(cookie);
    Ok(Status::Ok)
}

// Admin logout endpoint
#[post("/admin/logout")]
pub async fn admin_logout(
    mut db: Connection<RegistrationDB>,
    cookies: &CookieJar<'_>,
) -> Result<Status, Status> {
    if let Some(cookie) = cookies.get(AUTH_COOKIE) {
        let token = cookie.value();
        diesel::delete(admin_sessions::table.find(token))
            .execute(&mut db)
            .await
            .ok();
        cookies.remove(Cookie::from(AUTH_COOKIE));
    }
    Ok(Status::Ok)
}

// Check if admin is authenticated
#[get("/admin/check")]
pub async fn admin_check(admin: Option<Admin>) -> Json<bool> {
    Json(admin.is_some())
}

async fn load_registrations(
    db: &mut Connection<RegistrationDB>,
    include_unconfirmed: bool,
) -> QueryResult<Vec<(Registration, Session, StudyField)>> {
    let mut query = registrations::table
        .inner_join(sessions::table.inner_join(fields::table))
        .select((
            Registration::as_select(),
            Session::as_select(),
            StudyField::as_select(),
        ))
        .order((
            sessions::turnus,
            sessions::session_date,
            sessions::start_time,
            registrations::id,
        ))
        .into_boxed();

    if !include_unconfirmed {
        query = query.filter(registrations::confirmed.eq(true));
    }

    query.load(db).await
}

// Route to get all registrations (admin view)
#[get("/admin/registrations")]
pub async fn get_all_registrations(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
) -> Result<Json<Vec<RegistrationResponse>>, Status> {
    let all_registrations = load_registrations(&mut db, true).await.map_err(|e| {
        eprintln!("Error loading registrations: {}", e);
        Status::InternalServerError
    })?;

    let response: Vec<RegistrationResponse> = all_registrations
        .into_iter()
        .map(|(reg, session, field)| RegistrationResponse {
            id: reg.id,
            session: SessionInfo::new(&session, &field),
            student_first_name: reg.student_first_name,
            student_last_name: reg.student_last_name,
            guardian_first_name: reg.guardian_first_name,
            guardian_last_name: reg.guardian_last_name,
            guardian_phone: reg.guardian_phone,
            guardian_email: reg.guardian_email,
            confirmed: reg.confirmed,
            created_at: reg
                .created_at
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default(),
        })
        .collect();

    Ok(Json(response))
}

// Route to export registrations to Excel
#[get("/admin/registrations/export?<include_unconfirmed>")]
pub async fn export_registrations_excel(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    include_unconfirmed: Option<bool>,
) -> Result<(ContentType, Vec<u8>), Status> {
    let all_registrations = load_registrations(&mut db, include_unconfirmed.unwrap_or(false))
        .await
        .map_err(|e| {
            eprintln!("Error loading registrations: {}", e);
            Status::InternalServerError
        })?;

    let buf = build_workbook(&all_registrations).map_err(|e| {
        eprintln!("Error building excel file: {}", e);
        Status::InternalServerError
    })?;

    Ok((
        ContentType::new(
            "application",
            "vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        buf,
    ))
}

fn build_workbook(
    rows: &[(Registration, Session, StudyField)],
) -> Result<Vec<u8>, rust_xlsxwriter::XlsxError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    let headers = [
        "ID",
        "Meno študenta",
        "Priezvisko študenta",
        "Meno zákonného zástupcu",
        "Priezvisko zákonného zástupcu",
        "Email",
        "Telefón",
        "Turnus",
        "Dátum",
        "Začiatok",
        "Koniec",
        "Odbor",
        "Názov odboru",
        "Potvrdené",
        "Vytvorené",
    ];

    for (col, header) in headers.iter().enumerate() {
        worksheet.write_string(0, col as u16, *header)?;
    }

    for (i, (reg, session, field)) in rows.iter().enumerate() {
        let row = (i + 1) as u32;
        worksheet.write_number(row, 0, reg.id as f64)?;
        worksheet.write_string(row, 1, &reg.student_first_name)?;
        worksheet.write_string(row, 2, &reg.student_last_name)?;
        worksheet.write_string(row, 3, &reg.guardian_first_name)?;
        worksheet.write_string(row, 4, &reg.guardian_last_name)?;
        worksheet.write_string(row, 5, &reg.guardian_email)?;
        worksheet.write_string(row, 6, &reg.guardian_phone)?;
        worksheet.write_number(row, 7, session.turnus as f64)?;
        worksheet.write_string(row, 8, session.session_date.format("%d.%m.%Y").to_string())?;
        worksheet.write_string(row, 9, session.start_time.format("%H:%M").to_string())?;
        worksheet.write_string(row, 10, session.end_time.format("%H:%M").to_string())?;
        worksheet.write_string(row, 11, &field.code)?;
        worksheet.write_string(row, 12, &field.name)?;
        worksheet.write_string(row, 13, if reg.confirmed { "Áno" } else { "Nie" })?;
        let created_at = reg
            .created_at
            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();
        worksheet.write_string(row, 14, &created_at)?;
    }

    worksheet.autofit();
    worksheet.autofilter(0, 0, rows.len() as u32, (headers.len() - 1) as u16)?;

    workbook.save_to_buffer()
}

// Route to toggle registration status
#[post("/admin/toggle")]
pub async fn toggle_registration(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    state: &State<AppState>,
) -> Result<Json<bool>, Status> {
    let new_value =
        !std::sync::atomic::AtomicBool::load(&state.registration_enabled, Ordering::Relaxed);

    diesel::update(settings::table.find("registration_enabled"))
        .set(settings::value.eq(if new_value { "true" } else { "false" }))
        .execute(&mut db)
        .await
        .map_err(|e| {
            eprintln!("Error updating registration status: {}", e);
            Status::InternalServerError
        })?;

    state
        .registration_enabled
        .store(new_value, Ordering::Relaxed);

    Ok(Json(new_value))
}

// Route to confirm a registration
#[post("/admin/registrations/<id>/confirm")]
pub async fn confirm_registration(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
) -> Result<Status, Status> {
    diesel::update(registrations::table.find(id))
        .set(registrations::confirmed.eq(true))
        .execute(&mut db)
        .await
        .map_err(|e| {
            eprintln!("Error confirming registration: {}", e);
            Status::InternalServerError
        })?;

    Ok(Status::Ok)
}

// Route to delete a registration
#[delete("/admin/registrations/<id>")]
pub async fn delete_registration(
    _admin: Admin,
    mut db: Connection<RegistrationDB>,
    id: i32,
) -> Result<Status, Status> {
    diesel::delete(registrations::table.find(id))
        .execute(&mut db)
        .await
        .map_err(|e| {
            eprintln!("Error deleting registration: {}", e);
            Status::InternalServerError
        })?;

    Ok(Status::Ok)
}
