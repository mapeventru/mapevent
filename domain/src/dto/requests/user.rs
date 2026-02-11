use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct UserCreationRequest {
    pub last_name: Option<String>,
    pub first_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tg_account: String,
    pub password: Option<String>,
    // pub password_created: Option<String>,
}

impl UserCreationRequest {
    pub fn new(
        last_name: Option<String>,
        first_name: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        tg_account: String,
        password: Option<String>,
        // password_created: Option<String>,
    ) -> Self {
        Self {
            last_name,
            first_name,
            email,
            phone,
            tg_account,
            password,
            // password_created,
        }
    }
}

#[derive(Clone, Deserialize)]
pub struct UserEditRequest {
    // pub user_id: String,
    pub role: Option<String>,
    pub last_name: Option<String>,
    pub first_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tg_account: Option<String>,
    pub password: Option<String>,
    // pub password_created: Option<String>,
}
