use std::sync::{Arc, Mutex};
use std::thread;

use slint::ComponentHandle;

use crate::api_client::{self, ManagementSnapshot, Session};
use crate::app::AppWindow;
use crate::auth::{self, Credentials};
use crate::settings::{self, AppSettings};

#[derive(Clone)]
struct SessionContext {
    api_base_url: String,
    token: String,
    is_admin: bool,
}

pub fn bind_login(window: &AppWindow) {
    let session_store: Arc<Mutex<Option<SessionContext>>> = Arc::new(Mutex::new(None));
    bind_login_flow(window, session_store.clone());
    bind_admin_actions(window, session_store.clone());
    bind_logout(window, session_store);
}

fn bind_login_flow(window: &AppWindow, session_store: Arc<Mutex<Option<SessionContext>>>) {
    let weak_window = window.as_weak();

    window.on_login_requested(move |username, password, remember_password, api_base_url| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };

        let credentials =
            Credentials::new(username.to_string(), password.to_string(), remember_password);

        if let Err(message) = auth::validate(&credentials) {
            window.set_status_success(false);
            window.set_status_message(message.into());
            return;
        }

        let api_base_url = api_base_url.trim().to_string();
        if api_base_url.is_empty() {
            window.set_status_success(false);
            window.set_status_message("服务地址不能为空".into());
            return;
        }

        window.set_loading(true);
        window.set_status_success(false);
        window.set_status_message("正在连接认证服务...".into());

        let weak_window = window.as_weak();
        let session_store = session_store.clone();
        thread::spawn(move || {
            let result = api_client::login(&api_base_url, &credentials);

            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };

                window.set_loading(false);

                match result {
                    Ok(session) => {
                        if let Ok(mut guard) = session_store.lock() {
                            *guard = Some(SessionContext {
                                api_base_url: api_base_url.clone(),
                                token: session.token.clone(),
                                is_admin: session.is_admin,
                            });
                        }

                        let settings = AppSettings {
                            username: credentials.username.clone(),
                            remember_password: credentials.remember_password,
                            remembered_password: credentials
                                .remember_password
                                .then_some(credentials.password.clone()),
                            api_base_url: api_base_url.clone(),
                        };

                        let status_message = if let Err(error) = settings::save(&settings) {
                            format!("登录成功，但本地设置保存失败：{error}")
                        } else {
                            session.message.clone()
                        };

                        window.set_status_success(true);
                        window.set_status_message(status_message.into());
                        window.set_saved_username(credentials.username.clone().into());
                        window.set_saved_password(
                            if credentials.remember_password {
                                credentials.password.clone()
                            } else {
                                String::new()
                            }
                            .into(),
                        );
                        window.set_api_base_url(api_base_url.clone().into());
                        window.set_remember_password(credentials.remember_password);
                        window.set_welcome_name(session.display_name.clone().into());
                        window.set_session_summary(session.summary().into());
                        window.set_is_admin(session.is_admin);
                        apply_permission_flags(&window, &session.permission_codes, session.is_admin);
                        window.set_logged_in(true);
                        window.set_admin_loading(false);
                        window.set_admin_success(session.is_admin);
                        window.set_admin_message(
                            if session.is_admin {
                                "已获得管理员权限，可以加载用户、角色和菜单数据。"
                            } else {
                                "当前账号已登录，但不是管理员，无法访问管理接口。"
                            }
                            .into(),
                        );
                        reset_admin_forms(&window);
                        reset_admin_data(&window);

                        if session.is_admin {
                            load_admin_snapshot(window, session);
                        }
                    }
                    Err(error) => {
                        window.set_status_success(false);
                        window.set_status_message(error.into());
                    }
                }
            });
        });
    });
}

fn bind_admin_actions(window: &AppWindow, session_store: Arc<Mutex<Option<SessionContext>>>) {
    let weak_window = window.as_weak();
    let store_for_refresh = session_store.clone();
    window.on_refresh_admin_requested(move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        run_snapshot_refresh(&window, store_for_refresh.clone(), "正在刷新管理数据...");
    });

    let weak_window = window.as_weak();
    let store_for_create_user = session_store.clone();
    window.on_create_user_requested(move |username, password, display_name| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let username = username.trim().to_string();
        let password = password.trim().to_string();
        let display_name = display_name.trim().to_string();
        if username.is_empty() || password.is_empty() || display_name.is_empty() {
            window.set_admin_success(false);
            window.set_admin_message("创建用户时，用户名、密码、显示名都不能为空。".into());
            return;
        }
        let Some(session) = require_admin_session(&window, &store_for_create_user) else {
            return;
        };
        window.set_admin_loading(true);
        window.set_admin_success(false);
        window.set_admin_message("正在创建用户...".into());
        let weak_window = window.as_weak();
        let store = store_for_create_user.clone();
        thread::spawn(move || {
            let result = api_client::create_user(
                &session.api_base_url,
                &session.token,
                &username,
                &password,
                &display_name,
            );
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };
                match result {
                    Ok(message) => {
                        window.set_new_user_username("".into());
                        window.set_new_user_password("".into());
                        window.set_new_user_display_name("".into());
                        window.set_admin_success(true);
                        window.set_admin_message(message.into());
                        run_snapshot_refresh(&window, store, "正在同步最新数据...");
                    }
                    Err(error) => {
                        window.set_admin_loading(false);
                        window.set_admin_success(false);
                        window.set_admin_message(error.into());
                    }
                }
            });
        });
    });

    let weak_window = window.as_weak();
    let store_for_create_role = session_store.clone();
    window.on_create_role_requested(move |name, code, description| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let name = name.trim().to_string();
        let code = code.trim().to_string();
        let description = description.trim().to_string();
        if name.is_empty() || code.is_empty() {
            window.set_admin_success(false);
            window.set_admin_message("创建角色时，名称和编码不能为空。".into());
            return;
        }
        let Some(session) = require_admin_session(&window, &store_for_create_role) else {
            return;
        };
        window.set_admin_loading(true);
        window.set_admin_success(false);
        window.set_admin_message("正在创建角色...".into());
        let weak_window = window.as_weak();
        let store = store_for_create_role.clone();
        thread::spawn(move || {
            let result = api_client::create_role(
                &session.api_base_url,
                &session.token,
                &name,
                &code,
                if description.is_empty() {
                    None
                } else {
                    Some(description.as_str())
                },
            );
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };
                match result {
                    Ok(message) => {
                        window.set_new_role_name("".into());
                        window.set_new_role_code("".into());
                        window.set_new_role_description("".into());
                        window.set_admin_success(true);
                        window.set_admin_message(message.into());
                        run_snapshot_refresh(&window, store, "正在同步最新数据...");
                    }
                    Err(error) => {
                        window.set_admin_loading(false);
                        window.set_admin_success(false);
                        window.set_admin_message(error.into());
                    }
                }
            });
        });
    });

    let weak_window = window.as_weak();
    let store_for_create_menu = session_store.clone();
    window.on_create_menu_requested(move |parent_id, name, code, path, icon, sort_order| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let name = name.trim().to_string();
        let code = code.trim().to_string();
        let path = path.trim().to_string();
        let icon = icon.trim().to_string();
        if name.is_empty() || code.is_empty() || path.is_empty() {
            window.set_admin_success(false);
            window.set_admin_message("创建菜单时，名称、编码、路径不能为空。".into());
            return;
        }
        let Some(session) = require_admin_session(&window, &store_for_create_menu) else {
            return;
        };
        let parent_id = match optional_i32(parent_id.as_str()) {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };
        let sort_order = match required_i32(sort_order.as_str(), "排序号") {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };

        window.set_admin_loading(true);
        window.set_admin_success(false);
        window.set_admin_message("正在创建菜单...".into());
        let weak_window = window.as_weak();
        let store = store_for_create_menu.clone();
        thread::spawn(move || {
            let result = api_client::create_menu(
                &session.api_base_url,
                &session.token,
                parent_id,
                &name,
                &code,
                &path,
                if icon.is_empty() {
                    None
                } else {
                    Some(icon.as_str())
                },
                sort_order,
            );
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };
                match result {
                    Ok(message) => {
                        window.set_new_menu_parent_id("".into());
                        window.set_new_menu_name("".into());
                        window.set_new_menu_code("".into());
                        window.set_new_menu_path("".into());
                        window.set_new_menu_icon("".into());
                        window.set_new_menu_sort_order("0".into());
                        window.set_admin_success(true);
                        window.set_admin_message(message.into());
                        run_snapshot_refresh(&window, store, "正在同步最新数据...");
                    }
                    Err(error) => {
                        window.set_admin_loading(false);
                        window.set_admin_success(false);
                        window.set_admin_message(error.into());
                    }
                }
            });
        });
    });

    let weak_window = window.as_weak();
    let store_for_assign_user_roles = session_store.clone();
    window.on_assign_user_roles_requested(move |user_id, role_ids| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let Some(session) = require_admin_session(&window, &store_for_assign_user_roles) else {
            return;
        };
        let user_id = match required_i32(user_id.as_str(), "用户 ID") {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };
        let role_ids = match parse_csv_ids(role_ids.as_str(), "角色 ID 列表") {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };
        window.set_admin_loading(true);
        window.set_admin_success(false);
        window.set_admin_message("正在分配用户角色...".into());
        let weak_window = window.as_weak();
        let store = store_for_assign_user_roles.clone();
        thread::spawn(move || {
            let result =
                api_client::assign_user_roles(&session.api_base_url, &session.token, user_id, role_ids);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };
                match result {
                    Ok(message) => {
                        window.set_assign_user_id("".into());
                        window.set_assign_role_ids("".into());
                        window.set_admin_success(true);
                        window.set_admin_message(message.into());
                        run_snapshot_refresh(&window, store, "正在同步最新数据...");
                    }
                    Err(error) => {
                        window.set_admin_loading(false);
                        window.set_admin_success(false);
                        window.set_admin_message(error.into());
                    }
                }
            });
        });
    });

    let weak_window = window.as_weak();
    let store_for_assign_role_menus = session_store;
    window.on_assign_role_menus_requested(move |role_id, menu_ids| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let Some(session) = require_admin_session(&window, &store_for_assign_role_menus) else {
            return;
        };
        let role_id = match required_i32(role_id.as_str(), "角色 ID") {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };
        let menu_ids = match parse_csv_ids(menu_ids.as_str(), "菜单 ID 列表") {
            Ok(value) => value,
            Err(error) => {
                window.set_admin_success(false);
                window.set_admin_message(error.into());
                return;
            }
        };
        window.set_admin_loading(true);
        window.set_admin_success(false);
        window.set_admin_message("正在分配角色菜单...".into());
        let weak_window = window.as_weak();
        let store = store_for_assign_role_menus.clone();
        thread::spawn(move || {
            let result =
                api_client::assign_role_menus(&session.api_base_url, &session.token, role_id, menu_ids);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak_window.upgrade() else {
                    return;
                };
                match result {
                    Ok(message) => {
                        window.set_assign_menu_role_id("".into());
                        window.set_assign_menu_ids("".into());
                        window.set_admin_success(true);
                        window.set_admin_message(message.into());
                        run_snapshot_refresh(&window, store, "正在同步最新数据...");
                    }
                    Err(error) => {
                        window.set_admin_loading(false);
                        window.set_admin_success(false);
                        window.set_admin_message(error.into());
                    }
                }
            });
        });
    });
}

fn bind_logout(window: &AppWindow, session_store: Arc<Mutex<Option<SessionContext>>>) {
    let weak_window = window.as_weak();
    window.on_logout_requested(move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };

        if let Ok(mut guard) = session_store.lock() {
            *guard = None;
        }

        window.set_logged_in(false);
        window.set_loading(false);
        window.set_show_password(false);
        window.set_status_success(true);
        window.set_status_message("已安全退出，请重新登录。".into());
        window.set_is_admin(false);
        apply_permission_flags(&window, &[], false);
        window.set_session_summary("尚未登录".into());
        window.set_welcome_name("访客".into());
        window.set_admin_loading(false);
        window.set_admin_success(false);
        window.set_admin_message("登录后可访问后台管理功能。".into());
        reset_admin_data(&window);
        reset_admin_forms(&window);

        if !window.get_remember_password() {
            window.set_saved_password("".into());
        }
    });
}

fn load_admin_snapshot(window: AppWindow, session: Session) {
    let weak_window = window.as_weak();
    window.set_admin_loading(true);
    window.set_admin_success(false);
    window.set_admin_message("正在加载管理数据...".into());

    thread::spawn(move || {
        let result = api_client::fetch_management(
            session.endpoint.trim_end_matches("/auth/login"),
            &session.token,
        );
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak_window.upgrade() else {
                return;
            };
            apply_snapshot_result(&window, result);
        });
    });
}

fn run_snapshot_refresh(
    window: &AppWindow,
    session_store: Arc<Mutex<Option<SessionContext>>>,
    loading_message: &str,
) {
    let Some(session) = require_admin_session(window, &session_store) else {
        return;
    };

    window.set_admin_loading(true);
    window.set_admin_success(false);
    window.set_admin_message(loading_message.into());

    let weak_window = window.as_weak();
    thread::spawn(move || {
        let result = api_client::fetch_management(&session.api_base_url, &session.token);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak_window.upgrade() else {
                return;
            };
            apply_snapshot_result(&window, result);
        });
    });
}

fn apply_snapshot_result(window: &AppWindow, result: Result<ManagementSnapshot, String>) {
    window.set_admin_loading(false);
    match result {
        Ok(snapshot) => {
            window.set_admin_success(true);
            window.set_admin_message("管理数据已刷新。".into());
            window.set_users_count(snapshot.user_count as i32);
            window.set_roles_count(snapshot.role_count as i32);
            window.set_menus_count(snapshot.menu_count as i32);
            window.set_users_summary(snapshot.users_summary.into());
            window.set_roles_summary(snapshot.roles_summary.into());
            window.set_menus_summary(snapshot.menus_summary.into());
        }
        Err(error) => {
            window.set_admin_success(false);
            window.set_admin_message(error.into());
        }
    }
}

fn require_admin_session(
    window: &AppWindow,
    session_store: &Arc<Mutex<Option<SessionContext>>>,
) -> Option<SessionContext> {
    let session = session_store.lock().ok().and_then(|guard| guard.clone());
    match session {
        Some(session) if session.is_admin => Some(session),
        Some(_) => {
            window.set_admin_success(false);
            window.set_admin_message("当前账号不是管理员，无法执行该操作。".into());
            None
        }
        None => {
            window.set_admin_success(false);
            window.set_admin_message("当前没有有效登录会话，请重新登录。".into());
            None
        }
    }
}

fn reset_admin_data(window: &AppWindow) {
    window.set_users_count(0);
    window.set_roles_count(0);
    window.set_menus_count(0);
    window.set_users_summary("登录并刷新后显示用户数据。".into());
    window.set_roles_summary("登录并刷新后显示角色数据。".into());
    window.set_menus_summary("登录并刷新后显示菜单数据。".into());
}

fn reset_admin_forms(window: &AppWindow) {
    window.set_current_admin_section(0);
    window.set_new_user_username("".into());
    window.set_new_user_password("".into());
    window.set_new_user_display_name("".into());
    window.set_new_role_name("".into());
    window.set_new_role_code("".into());
    window.set_new_role_description("".into());
    window.set_new_menu_parent_id("".into());
    window.set_new_menu_name("".into());
    window.set_new_menu_code("".into());
    window.set_new_menu_path("".into());
    window.set_new_menu_icon("".into());
    window.set_new_menu_sort_order("0".into());
    window.set_assign_user_id("".into());
    window.set_assign_role_ids("".into());
    window.set_assign_menu_role_id("".into());
    window.set_assign_menu_ids("".into());
}

fn apply_permission_flags(window: &AppWindow, permission_codes: &[String], is_admin: bool) {
    let has = |code: &str| is_admin || permission_codes.iter().any(|item| item == code);

    window.set_can_refresh_admin(has("admin:refresh"));
    window.set_can_create_user(has("user:create"));
    window.set_can_create_role(has("role:create"));
    window.set_can_create_menu(has("menu:create"));
    window.set_can_assign_user_roles(has("user:assign-role"));
    window.set_can_assign_role_menus(has("role:assign-menu"));
}

fn parse_csv_ids(text: &str, field_name: &str) -> Result<Vec<i32>, String> {
    let ids = text
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .parse::<i32>()
                .map_err(|_| format!("{field_name} 中包含无效数字：{value}"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        return Err(format!("{field_name} 不能为空"));
    }

    Ok(ids)
}

fn required_i32(text: &str, field_name: &str) -> Result<i32, String> {
    text.trim()
        .parse::<i32>()
        .map_err(|_| format!("{field_name} 必须是整数"))
}

fn optional_i32(text: &str) -> Result<Option<i32>, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<i32>()
        .map(Some)
        .map_err(|_| "父级菜单 ID 必须是整数，留空表示顶级菜单".to_string())
}
