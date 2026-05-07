use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const SETTINGS_FILE_NAME: &str = "slint_gui.settings.json";
const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:8080/api";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub username: String,
    pub remember_password: bool,
    pub remembered_password: Option<String>,
    pub api_base_url: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            username: String::new(),
            remember_password: false,
            remembered_password: None,
            api_base_url: default_api_base_url(),
        }
    }
}

impl AppSettings {
    pub fn password_or_default(&self) -> String {
        if self.remember_password {
            self.remembered_password.clone().unwrap_or_default()
        } else {
            String::new()
        }
    }
}

pub fn load() -> io::Result<AppSettings> {
    let path = settings_path()?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content = fs::read_to_string(path)?;
    let parsed: AppSettings = serde_json::from_str(&content)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    Ok(AppSettings {
        api_base_url: if parsed.api_base_url.trim().is_empty() {
            default_api_base_url()
        } else {
            parsed.api_base_url
        },
        ..parsed
    })
}

pub fn save(settings: &AppSettings) -> io::Result<()> {
    let path = settings_path()?;
    let content = serde_json::to_string_pretty(settings)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(path, content)
}

fn settings_path() -> io::Result<PathBuf> {
    Ok(std::env::current_dir()?.join(SETTINGS_FILE_NAME))
}

fn default_api_base_url() -> String {
    std::env::var("SLINT_GUI_API_BASE_URL").unwrap_or_else(|_| DEFAULT_API_BASE_URL.to_string())
}
