use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::auth::Credentials;

#[derive(Debug, Clone)]
pub struct Session {
    pub display_name: String,
    pub token: String,
    pub endpoint: String,
    pub message: String,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
}

impl Session {
    pub fn summary(&self) -> String {
        let roles = if self.role_codes.is_empty() {
            "无角色".to_string()
        } else {
            self.role_codes.join(", ")
        };
        format!(
            "认证服务：{} | 角色：{} | 令牌：{}",
            self.endpoint,
            roles,
            mask_token(&self.token)
        )
    }
}

#[derive(Debug, Clone)]
pub struct ManagementSnapshot {
    pub user_count: usize,
    pub role_count: usize,
    pub menu_count: usize,
    pub users_summary: String,
    pub roles_summary: String,
    pub menus_summary: String,
}

#[derive(Debug, Serialize)]
struct LoginRequest<'a> {
    username: &'a str,
    password: &'a str,
    remember_me: bool,
}

#[derive(Debug, Serialize)]
pub struct CreateUserRequest<'a> {
    pub username: &'a str,
    pub password: &'a str,
    pub display_name: &'a str,
}

#[derive(Debug, Serialize)]
pub struct CreateRoleRequest<'a> {
    pub name: &'a str,
    pub code: &'a str,
    pub description: Option<&'a str>,
}

#[derive(Debug, Serialize)]
pub struct CreateMenuRequest<'a> {
    pub parent_id: Option<i32>,
    pub name: &'a str,
    pub code: &'a str,
    pub path: &'a str,
    pub icon: Option<&'a str>,
    pub sort_order: i32,
}

#[derive(Debug, Serialize)]
struct AssignIdsRequest {
    ids: Vec<i32>,
}

#[derive(Debug, Deserialize)]
struct ApiEnvelope<T> {
    message: String,
    data: T,
}

#[derive(Debug, Deserialize)]
struct LoginData {
    token: String,
    display_name: String,
    #[serde(default)]
    role_codes: Vec<String>,
    #[serde(default)]
    permission_codes: Vec<String>,
    #[serde(default)]
    is_admin: bool,
}

#[derive(Debug, Deserialize)]
struct UserItem {
    id: i32,
    username: String,
    display_name: String,
    #[serde(default)]
    role_ids: Vec<i32>,
}

#[derive(Debug, Deserialize)]
struct RoleItem {
    id: i32,
    name: String,
    code: String,
    description: Option<String>,
    #[serde(default)]
    menu_ids: Vec<i32>,
}

#[derive(Debug, Deserialize)]
struct MenuItem {
    id: i32,
    parent_id: Option<i32>,
    name: String,
    code: String,
    path: String,
    icon: Option<String>,
    sort_order: i32,
}

pub fn login(api_base_url: &str, credentials: &Credentials) -> Result<Session, String> {
    let base_url = api_base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/auth/login");
    let client = client()?;

    let response = client
        .post(&endpoint)
        .json(&LoginRequest {
            username: credentials.username.trim(),
            password: credentials.password.trim(),
            remember_me: credentials.remember_password,
        })
        .send()
        .map_err(|error| format!("请求登录接口失败：{error}"))?;

    let body = parse_response::<LoginData>(response)?;
    Ok(Session {
        display_name: body.data.display_name,
        token: body.data.token,
        endpoint,
        message: body.message,
        role_codes: body.data.role_codes,
        permission_codes: body.data.permission_codes,
        is_admin: body.data.is_admin,
    })
}

pub fn fetch_management(api_base_url: &str, token: &str) -> Result<ManagementSnapshot, String> {
    let users = send_authorized_empty::<Vec<UserItem>>(api_base_url, token, Method::GET, "/users")?;
    let roles = send_authorized_empty::<Vec<RoleItem>>(api_base_url, token, Method::GET, "/roles")?;
    let menus = send_authorized_empty::<Vec<MenuItem>>(api_base_url, token, Method::GET, "/menus")?;

    Ok(ManagementSnapshot {
        user_count: users.data.len(),
        role_count: roles.data.len(),
        menu_count: menus.data.len(),
        users_summary: users_summary(&users.data),
        roles_summary: roles_summary(&roles.data),
        menus_summary: menus_summary(&menus.data),
    })
}

pub fn create_user(
    api_base_url: &str,
    token: &str,
    username: &str,
    password: &str,
    display_name: &str,
) -> Result<String, String> {
    let response = send_authorized_json::<Value, _>(
        api_base_url,
        token,
        Method::POST,
        "/users",
        Some(CreateUserRequest {
            username,
            password,
            display_name,
        }),
    )?;
    Ok(response.message)
}

pub fn create_role(
    api_base_url: &str,
    token: &str,
    name: &str,
    code: &str,
    description: Option<&str>,
) -> Result<String, String> {
    let response = send_authorized_json::<Value, _>(
        api_base_url,
        token,
        Method::POST,
        "/roles",
        Some(CreateRoleRequest {
            name,
            code,
            description,
        }),
    )?;
    Ok(response.message)
}

pub fn create_menu(
    api_base_url: &str,
    token: &str,
    parent_id: Option<i32>,
    name: &str,
    code: &str,
    path: &str,
    icon: Option<&str>,
    sort_order: i32,
) -> Result<String, String> {
    let response = send_authorized_json::<Value, _>(
        api_base_url,
        token,
        Method::POST,
        "/menus",
        Some(CreateMenuRequest {
            parent_id,
            name,
            code,
            path,
            icon,
            sort_order,
        }),
    )?;
    Ok(response.message)
}

pub fn assign_user_roles(
    api_base_url: &str,
    token: &str,
    user_id: i32,
    role_ids: Vec<i32>,
) -> Result<String, String> {
    let path = format!("/users/{user_id}/roles");
    let response = send_authorized_json::<Value, _>(
        api_base_url,
        token,
        Method::POST,
        &path,
        Some(AssignIdsRequest { ids: role_ids }),
    )?;
    Ok(response.message)
}

pub fn assign_role_menus(
    api_base_url: &str,
    token: &str,
    role_id: i32,
    menu_ids: Vec<i32>,
) -> Result<String, String> {
    let path = format!("/roles/{role_id}/menus");
    let response = send_authorized_json::<Value, _>(
        api_base_url,
        token,
        Method::POST,
        &path,
        Some(AssignIdsRequest { ids: menu_ids }),
    )?;
    Ok(response.message)
}

fn send_authorized_empty<T: for<'de> Deserialize<'de>>(
    api_base_url: &str,
    token: &str,
    method: Method,
    path: &str,
) -> Result<ApiEnvelope<T>, String> {
    let client = client()?;
    let url = format!("{}{}", api_base_url.trim_end_matches('/'), path);
    let response = client
        .request(method, &url)
        .bearer_auth(token)
        .header("Accept", "application/json")
        .send()
        .map_err(|error| format!("请求 {path} 失败：{error}"))?;
    parse_response::<T>(response)
}

fn send_authorized_json<T: for<'de> Deserialize<'de>, B: Serialize>(
    api_base_url: &str,
    token: &str,
    method: Method,
    path: &str,
    body: B,
) -> Result<ApiEnvelope<T>, String> {
    let client = client()?;
    let url = format!("{}{}", api_base_url.trim_end_matches('/'), path);
    let response = client
        .request(method, &url)
        .bearer_auth(token)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .map_err(|error| format!("请求 {path} 失败：{error}"))?;
    parse_response::<T>(response)
}

fn parse_response<T: for<'de> Deserialize<'de>>(
    response: reqwest::blocking::Response,
) -> Result<ApiEnvelope<T>, String> {
    let status = response.status();
    let body = response
        .text()
        .map_err(|error| format!("读取接口响应失败：{error}"))?;

    if !status.is_success() {
        let json = serde_json::from_str::<Value>(&body).ok();
        let message = json
            .as_ref()
            .and_then(extract_message)
            .unwrap_or_else(|| format!("服务返回 HTTP {}", status.as_u16()));
        return Err(message);
    }

    serde_json::from_str::<ApiEnvelope<T>>(&body)
        .map_err(|error| format!("解析接口响应失败：{error}"))
}

fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|error| format!("无法创建 HTTP 客户端：{error}"))
}

fn users_summary(items: &[UserItem]) -> String {
    if items.is_empty() {
        return "暂无用户".to_string();
    }

    items
        .iter()
        .take(8)
        .map(|item| {
            format!(
                "#{} {} ({}) | 角色 {:?}",
                item.id, item.display_name, item.username, item.role_ids
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn roles_summary(items: &[RoleItem]) -> String {
    if items.is_empty() {
        return "暂无角色".to_string();
    }

    items
        .iter()
        .take(8)
        .map(|item| {
            let description = item
                .description
                .as_deref()
                .filter(|text| !text.is_empty())
                .unwrap_or("无描述");
            format!(
                "#{} {} [{}] | 菜单 {:?} | {}",
                item.id, item.name, item.code, item.menu_ids, description
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn menus_summary(items: &[MenuItem]) -> String {
    if items.is_empty() {
        return "暂无菜单".to_string();
    }

    items
        .iter()
        .take(10)
        .map(|item| {
            let icon = item.icon.as_deref().unwrap_or("-");
            format!(
                "#{} {} [{}] -> {} | parent {:?} | icon {} | sort {}",
                item.id, item.name, item.code, item.path, item.parent_id, icon, item.sort_order
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn extract_message(value: &Value) -> Option<String> {
    value
        .get("message")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| value.get("msg").and_then(Value::as_str).map(ToOwned::to_owned))
        .or_else(|| value.get("error").and_then(Value::as_str).map(ToOwned::to_owned))
}

fn mask_token(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    if chars.len() <= 8 {
        return token.to_string();
    }

    let prefix: String = chars.iter().take(4).collect();
    let suffix: String = chars.iter().rev().take(4).rev().collect();
    format!("{prefix}...{suffix}")
}
