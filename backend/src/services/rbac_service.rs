use std::collections::HashMap;

use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};

use crate::{
    dto::rbac::{
        CreateMenuRequest, CreateRoleRequest, CreateUserRequest, MenuItem, RoleItem, UserItem,
    },
    entities::{menu, role, role_menu, user, user_role},
    error::AppError,
};

#[derive(Clone)]
pub struct RbacService {
    db: DatabaseConnection,
}

impl RbacService {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn list_users(&self) -> Result<Vec<UserItem>, AppError> {
        let users = user::Entity::find()
            .order_by_asc(user::Column::Id)
            .all(&self.db)
            .await
            .map_err(|e| internal_error("查询用户列表失败", e))?;
        let user_roles = user_role::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| internal_error("查询用户角色关联失败", e))?;

        let mut role_map: HashMap<i32, Vec<i32>> = HashMap::new();
        for item in user_roles {
            role_map.entry(item.user_id).or_default().push(item.role_id);
        }

        Ok(users
            .into_iter()
            .map(|item| UserItem {
                id: item.id,
                username: item.username,
                display_name: item.display_name,
                role_ids: role_map.remove(&item.id).unwrap_or_default(),
            })
            .collect())
    }

    pub async fn create_user(&self, payload: CreateUserRequest) -> Result<(), AppError> {
        if payload.username.trim().is_empty()
            || payload.password.trim().is_empty()
            || payload.display_name.trim().is_empty()
        {
            return Err(AppError::BadRequest("用户名、密码、显示名都不能为空".to_string()));
        }

        let exists = user::Entity::find()
            .filter(user::Column::Username.eq(payload.username.trim()))
            .one(&self.db)
            .await
            .map_err(|e| internal_error("检查用户是否存在失败", e))?;
        if exists.is_some() {
            return Err(AppError::BadRequest("用户名已存在".to_string()));
        }

        let password_hash = crate::services::auth_service::hash_password(payload.password.trim())
            .map_err(|e| internal_error("生成密码哈希失败", e))?;

        user::ActiveModel {
            username: Set(payload.username.trim().to_string()),
            password_hash: Set(password_hash),
            display_name: Set(payload.display_name.trim().to_string()),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        }
        .insert(&self.db)
        .await
        .map_err(|e| internal_error("创建用户失败", e))?;

        Ok(())
    }

    pub async fn list_roles(&self) -> Result<Vec<RoleItem>, AppError> {
        let roles = role::Entity::find()
            .order_by_asc(role::Column::Id)
            .all(&self.db)
            .await
            .map_err(|e| internal_error("查询角色列表失败", e))?;
        let role_menus = role_menu::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| internal_error("查询角色菜单关联失败", e))?;

        let mut menu_map: HashMap<i32, Vec<i32>> = HashMap::new();
        for item in role_menus {
            menu_map.entry(item.role_id).or_default().push(item.menu_id);
        }

        Ok(roles
            .into_iter()
            .map(|item| RoleItem {
                id: item.id,
                name: item.name,
                code: item.code,
                description: item.description,
                menu_ids: menu_map.remove(&item.id).unwrap_or_default(),
            })
            .collect())
    }

    pub async fn create_role(&self, payload: CreateRoleRequest) -> Result<(), AppError> {
        if payload.name.trim().is_empty() || payload.code.trim().is_empty() {
            return Err(AppError::BadRequest("角色名称和编码不能为空".to_string()));
        }

        let exists = role::Entity::find()
            .filter(role::Column::Code.eq(payload.code.trim()))
            .one(&self.db)
            .await
            .map_err(|e| internal_error("检查角色是否存在失败", e))?;
        if exists.is_some() {
            return Err(AppError::BadRequest("角色编码已存在".to_string()));
        }

        role::ActiveModel {
            name: Set(payload.name.trim().to_string()),
            code: Set(payload.code.trim().to_string()),
            description: Set(payload.description.map(|s| s.trim().to_string())),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        }
        .insert(&self.db)
        .await
        .map_err(|e| internal_error("创建角色失败", e))?;

        Ok(())
    }

    pub async fn list_menus(&self) -> Result<Vec<MenuItem>, AppError> {
        let menus = menu::Entity::find()
            .order_by_asc(menu::Column::SortOrder)
            .order_by_asc(menu::Column::Id)
            .all(&self.db)
            .await
            .map_err(|e| internal_error("查询菜单列表失败", e))?;

        Ok(menus
            .into_iter()
            .map(|item| MenuItem {
                id: item.id,
                parent_id: item.parent_id,
                name: item.name,
                code: item.code,
                path: item.path,
                icon: item.icon,
                sort_order: item.sort_order,
            })
            .collect())
    }

    pub async fn create_menu(&self, payload: CreateMenuRequest) -> Result<(), AppError> {
        if payload.name.trim().is_empty()
            || payload.code.trim().is_empty()
            || payload.path.trim().is_empty()
        {
            return Err(AppError::BadRequest("菜单名称、编码、路径不能为空".to_string()));
        }

        let exists = menu::Entity::find()
            .filter(menu::Column::Code.eq(payload.code.trim()))
            .one(&self.db)
            .await
            .map_err(|e| internal_error("检查菜单是否存在失败", e))?;
        if exists.is_some() {
            return Err(AppError::BadRequest("菜单编码已存在".to_string()));
        }

        menu::ActiveModel {
            parent_id: Set(payload.parent_id),
            name: Set(payload.name.trim().to_string()),
            code: Set(payload.code.trim().to_string()),
            path: Set(payload.path.trim().to_string()),
            icon: Set(payload.icon.map(|s| s.trim().to_string())),
            sort_order: Set(payload.sort_order),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        }
        .insert(&self.db)
        .await
        .map_err(|e| internal_error("创建菜单失败", e))?;

        Ok(())
    }

    pub async fn assign_user_roles(&self, user_id: i32, role_ids: Vec<i32>) -> Result<(), AppError> {
        let user_exists = user::Entity::find_by_id(user_id)
            .one(&self.db)
            .await
            .map_err(|e| internal_error("查询用户失败", e))?;
        if user_exists.is_none() {
            return Err(AppError::BadRequest("用户不存在".to_string()));
        }

        user_role::Entity::delete_many()
            .filter(user_role::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .map_err(|e| internal_error("清理用户角色关联失败", e))?;

        for role_id in dedup_ids(role_ids) {
            user_role::ActiveModel {
                user_id: Set(user_id),
                role_id: Set(role_id),
                created_at: Set(Utc::now()),
                ..Default::default()
            }
            .insert(&self.db)
            .await
            .map_err(|e| internal_error("分配用户角色失败", e))?;
        }

        Ok(())
    }

    pub async fn assign_role_menus(&self, role_id: i32, menu_ids: Vec<i32>) -> Result<(), AppError> {
        let role_exists = role::Entity::find_by_id(role_id)
            .one(&self.db)
            .await
            .map_err(|e| internal_error("查询角色失败", e))?;
        if role_exists.is_none() {
            return Err(AppError::BadRequest("角色不存在".to_string()));
        }

        role_menu::Entity::delete_many()
            .filter(role_menu::Column::RoleId.eq(role_id))
            .exec(&self.db)
            .await
            .map_err(|e| internal_error("清理角色菜单关联失败", e))?;

        for menu_id in dedup_ids(menu_ids) {
            role_menu::ActiveModel {
                role_id: Set(role_id),
                menu_id: Set(menu_id),
                created_at: Set(Utc::now()),
                ..Default::default()
            }
            .insert(&self.db)
            .await
            .map_err(|e| internal_error("分配角色菜单失败", e))?;
        }

        Ok(())
    }
}

fn dedup_ids(ids: Vec<i32>) -> Vec<i32> {
    let mut ids = ids;
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn internal_error(context: &'static str, error: impl std::fmt::Display) -> AppError {
    tracing::error!("{context}: {error}");
    AppError::Internal("服务器内部错误，请稍后重试".to_string())
}
