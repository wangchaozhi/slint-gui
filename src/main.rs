mod app;
mod api_client;
mod auth;
mod settings;
mod ui_controller;

fn main() -> Result<(), slint::PlatformError> {
    app::run()
}
