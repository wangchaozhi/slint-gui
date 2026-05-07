use slint::ComponentHandle;

use crate::{settings, ui_controller};

slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    let stored_settings = settings::load().unwrap_or_default();

    window.set_logged_in(false);
    window.set_loading(false);
    window.set_status_message("请输入账号和密码".into());
    window.set_status_success(false);
    window.set_remember_password(stored_settings.remember_password);
    window.set_show_password(false);
    window.set_saved_username(stored_settings.username.clone().into());
    window.set_saved_password(stored_settings.password_or_default().into());
    window.set_api_base_url(stored_settings.api_base_url.clone().into());
    window.set_welcome_name("访客".into());
    window.set_session_summary("尚未登录".into());
    window.set_is_admin(false);
    window.set_can_refresh_admin(false);
    window.set_can_create_user(false);
    window.set_can_create_role(false);
    window.set_can_create_menu(false);
    window.set_can_assign_user_roles(false);
    window.set_can_assign_role_menus(false);
    window.set_admin_loading(false);
    window.set_admin_success(false);
    window.set_admin_message("登录后可访问后台管理功能。".into());
    window.set_users_count(0);
    window.set_roles_count(0);
    window.set_menus_count(0);
    window.set_users_summary("登录并刷新后显示用户数据。".into());
    window.set_roles_summary("登录并刷新后显示角色数据。".into());
    window.set_menus_summary("登录并刷新后显示菜单数据。".into());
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

    ui_controller::bind_login(&window);

    window.run()
}
