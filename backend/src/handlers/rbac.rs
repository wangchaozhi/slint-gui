use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use crate::{
    app::AppState,
    dto::rbac::{
        AssignIdsRequest, CreateMenuRequest, CreateRoleRequest, CreateUserRequest, ListMenusResponse,
        ListRolesResponse, ListUsersResponse, MutationResponse,
    },
    error::AppError,
};

pub async fn list_users(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ListUsersResponse>, AppError> {
    require_admin(&state, &headers)?;
    let data = state.rbac_service.list_users().await?;
    Ok(Json(ListUsersResponse {
        message: "获取用户列表成功".to_string(),
        data,
    }))
}

pub async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<MutationResponse>, AppError> {
    require_admin(&state, &headers)?;
    state.rbac_service.create_user(payload).await?;
    Ok(Json(MutationResponse {
        message: "创建用户成功".to_string(),
    }))
}

pub async fn list_roles(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ListRolesResponse>, AppError> {
    require_admin(&state, &headers)?;
    let data = state.rbac_service.list_roles().await?;
    Ok(Json(ListRolesResponse {
        message: "获取角色列表成功".to_string(),
        data,
    }))
}

pub async fn create_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateRoleRequest>,
) -> Result<Json<MutationResponse>, AppError> {
    require_admin(&state, &headers)?;
    state.rbac_service.create_role(payload).await?;
    Ok(Json(MutationResponse {
        message: "创建角色成功".to_string(),
    }))
}

pub async fn list_menus(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ListMenusResponse>, AppError> {
    require_admin(&state, &headers)?;
    let data = state.rbac_service.list_menus().await?;
    Ok(Json(ListMenusResponse {
        message: "获取菜单列表成功".to_string(),
        data,
    }))
}

pub async fn create_menu(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateMenuRequest>,
) -> Result<Json<MutationResponse>, AppError> {
    require_admin(&state, &headers)?;
    state.rbac_service.create_menu(payload).await?;
    Ok(Json(MutationResponse {
        message: "创建菜单成功".to_string(),
    }))
}

pub async fn assign_user_roles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<i32>,
    Json(payload): Json<AssignIdsRequest>,
) -> Result<Json<MutationResponse>, AppError> {
    require_admin(&state, &headers)?;
    state.rbac_service.assign_user_roles(user_id, payload.ids).await?;
    Ok(Json(MutationResponse {
        message: "分配用户角色成功".to_string(),
    }))
}

pub async fn assign_role_menus(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(role_id): Path<i32>,
    Json(payload): Json<AssignIdsRequest>,
) -> Result<Json<MutationResponse>, AppError> {
    require_admin(&state, &headers)?;
    state.rbac_service.assign_role_menus(role_id, payload.ids).await?;
    Ok(Json(MutationResponse {
        message: "分配角色菜单成功".to_string(),
    }))
}

fn require_admin(state: &AppState, headers: &HeaderMap) -> Result<(), AppError> {
    let token = crate::handlers::auth::bearer_token(headers)?;
    let claims = state.auth_service.verify_token(token)?;
    if claims.is_admin || claims.role_codes.iter().any(|role| role == "admin") {
        Ok(())
    } else {
        Err(AppError::Forbidden("当前账号没有管理员权限".to_string()))
    }
}
