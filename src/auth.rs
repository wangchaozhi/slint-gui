#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub remember_password: bool,
}

impl Credentials {
    pub fn new(
        username: impl Into<String>,
        password: impl Into<String>,
        remember_password: bool,
    ) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
            remember_password,
        }
    }
}

pub fn validate(credentials: &Credentials) -> Result<(), String> {
    let username = credentials.username.trim();
    let password = credentials.password.trim();

    if username.is_empty() {
        return Err("账号不能为空".into());
    }

    if password.is_empty() {
        return Err("密码不能为空".into());
    }

    if password.len() < 6 {
        return Err("密码长度不能少于 6 位".into());
    }

    Ok(())
}
