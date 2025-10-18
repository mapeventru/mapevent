use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct UserCreationRequest {
    pub last_name: String,
    pub first_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tg_account: String,
}

impl UserCreationRequest {
    pub fn new(
        last_name: String,
        first_name: String,
        email: Option<String>,
        phone: Option<String>,
        tg_account: String,
    ) -> Self {
        Self {
            last_name,
            first_name,
            email,
            phone,
            tg_account,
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
}
