use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoleRequest {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMenuRequest {
    pub parent_id: Option<i32>,
    pub name: String,
    pub code: String,
    pub path: String,
    pub icon: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Debug, Deserialize)]
pub struct AssignIdsRequest {
    pub ids: Vec<i32>,
}

#[derive(Debug, Serialize)]
pub struct UserItem {
    pub id: i32,
    pub username: String,
    pub display_name: String,
    pub role_ids: Vec<i32>,
}

#[derive(Debug, Serialize)]
pub struct RoleItem {
    pub id: i32,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub menu_ids: Vec<i32>,
}

#[derive(Debug, Serialize)]
pub struct MenuItem {
    pub id: i32,
    pub parent_id: Option<i32>,
    pub name: String,
    pub code: String,
    pub path: String,
    pub icon: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Serialize)]
pub struct ListUsersResponse {
    pub message: String,
    pub data: Vec<UserItem>,
}

#[derive(Debug, Serialize)]
pub struct ListRolesResponse {
    pub message: String,
    pub data: Vec<RoleItem>,
}

#[derive(Debug, Serialize)]
pub struct ListMenusResponse {
    pub message: String,
    pub data: Vec<MenuItem>,
}

#[derive(Debug, Serialize)]
pub struct MutationResponse {
    pub message: String,
}
