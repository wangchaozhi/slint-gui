use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub remember_me: bool,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub message: String,
    pub data: SessionData,
}

#[derive(Debug, Serialize)]
pub struct SessionData {
    pub token: String,
    pub username: String,
    pub display_name: String,
    pub expires_at: i64,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
}

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub message: String,
    pub data: MeData,
}

#[derive(Debug, Serialize)]
pub struct MeData {
    pub user_id: i32,
    pub username: String,
    pub display_name: String,
    pub expires_at: i64,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
}

#[derive(Debug, Serialize)]
pub struct BasicResponse {
    pub message: String,
}
