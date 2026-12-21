use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use rocket::serde::{Deserialize, Serialize};
use rocket_db_pools::diesel::prelude::*;

use crate::schema::{admin_sessions, fields, registrations, sessions, settings};

// ---------------------------------------------------------------------------
// Database rows
// ---------------------------------------------------------------------------

/// A field of study (odbor), e.g. "ELE - Elektrotechnika"
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = fields)]
pub struct StudyField {
    pub id: i32,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = fields)]
pub struct StudyFieldChanges {
    pub code: String,
    pub name: String,
}

/// A single field-day session (termín) belonging to a turnus
#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = sessions)]
pub struct Session {
    pub id: i32,
    pub field_id: i32,
    pub session_date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub max_capacity: i32,
    pub turnus: i32,
}

#[derive(Debug, Clone, Insertable, AsChangeset)]
#[diesel(table_name = sessions)]
pub struct SessionChanges {
    pub field_id: i32,
    pub session_date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub max_capacity: i32,
    pub turnus: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = registrations)]
pub struct Registration {
    pub id: i32,
    pub session_id: i32,
    pub student_first_name: String,
    pub student_last_name: String,
    pub guardian_first_name: String,
    pub guardian_last_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
    pub confirmed: bool,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = registrations)]
pub struct NewRegistration {
    pub session_id: i32,
    pub student_first_name: String,
    pub student_last_name: String,
    pub guardian_first_name: String,
    pub guardian_last_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = settings)]
pub struct Setting {
    pub key_name: String,
    pub value: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = admin_sessions)]
pub struct AdminSession {
    pub session_token: String,
    pub created_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>,
    pub ip_address: Option<String>,
}

// ---------------------------------------------------------------------------
// API requests
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct CreateRegistrationRequest {
    pub session_id: i32,
    pub student_first_name: String,
    pub student_last_name: String,
    pub guardian_first_name: String,
    pub guardian_last_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
}

#[derive(Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct AdminLoginRequest {
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct FieldRequest {
    pub code: String,
    pub name: String,
}

/// Dates are "YYYY-MM-DD", times are "HH:MM" (what `<input type="date|time">` produce)
#[derive(Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct SessionRequest {
    pub field_id: i32,
    pub turnus: i32,
    pub session_date: String,
    pub start_time: String,
    pub end_time: String,
    pub max_capacity: i32,
}

// ---------------------------------------------------------------------------
// API responses
// ---------------------------------------------------------------------------

/// Error body returned by the API: `{ "error": "message shown to the user" }`
#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct ErrorBody {
    pub error: String,
}

/// A session joined with its field, with dates/times already formatted
#[derive(Debug, Clone, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct SessionInfo {
    pub id: i32,
    pub field_id: i32,
    pub field_code: String,
    pub field_name: String,
    /// YYYY-MM-DD
    pub session_date: String,
    /// HH:MM
    pub start_time: String,
    /// HH:MM
    pub end_time: String,
    pub max_capacity: i32,
    pub turnus: i32,
}

impl SessionInfo {
    pub fn new(session: &Session, field: &StudyField) -> Self {
        SessionInfo {
            id: session.id,
            field_id: session.field_id,
            field_code: field.code.clone(),
            field_name: field.name.clone(),
            session_date: session.session_date.format("%Y-%m-%d").to_string(),
            start_time: session.start_time.format("%H:%M").to_string(),
            end_time: session.end_time.format("%H:%M").to_string(),
            max_capacity: session.max_capacity,
            turnus: session.turnus,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct SessionWithAvailability {
    #[serde(flatten)]
    pub session: SessionInfo,
    pub available_spots: i32,
}

#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct AdminSessionInfo {
    #[serde(flatten)]
    pub session: SessionInfo,
    pub confirmed_count: i64,
    pub pending_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct RegistrationResponse {
    pub id: i32,
    pub session: SessionInfo,
    pub student_first_name: String,
    pub student_last_name: String,
    pub guardian_first_name: String,
    pub guardian_last_name: String,
    pub guardian_phone: String,
    pub guardian_email: String,
    pub confirmed: bool,
    pub created_at: String,
}
