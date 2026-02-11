use chrono::{Duration, Utc};
use domain::entities::{identifiers::UserID, user::UserRole};
use domain::errors::{ApiError, ErrorHandlingUtils};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use log::error;
use serde::{Deserialize, Serialize};
use std::env;
use std::str::FromStr;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug)]
pub enum JWTError {
    InvalidToken,
    ExpiredToken,
    CreationError,
}

impl std::fmt::Display for JWTError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_name = match self {
            Self::InvalidToken => "InvalidToken",
            Self::ExpiredToken => "ExpiredToken",
            Self::CreationError => "CreationError",
        };
        f.write_str(str_name)
    }
}

pub struct JWTService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JWTService {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret".to_string());

        let encoding_key = EncodingKey::from_secret(secret.as_ref());
        let decoding_key = DecodingKey::from_secret(secret.as_ref());

        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;

        Ok(Self {
            encoding_key,
            decoding_key,
            validation,
        })
    }

    pub fn generate_token(&self, user_id: UserID<i32>, role: UserRole) -> Result<String, JWTError> {
        let now = Utc::now();
        let exp = now + Duration::hours(24);

        let claims = Claims {
            user_id: user_id.inner().to_string(),
            role: role.to_str().to_owned(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        encode(&Header::default(), &claims, &self.encoding_key).map_err(|_| JWTError::CreationError)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, JWTError> {
        let token_data =
            decode::<Claims>(token, &self.decoding_key, &self.validation).map_err(|e| {
                match e.kind() {
                    jsonwebtoken::errors::ErrorKind::ExpiredSignature => JWTError::ExpiredToken,
                    _ => JWTError::InvalidToken,
                }
            })?;

        Ok(token_data.claims)
    }

    pub fn extract_user_info_from_token(
        &self,
        token: &str,
    ) -> Result<(UserID<i32>, UserRole), ApiError> {
        let claims = self.verify_token(token).map_err(|e| {
            let err_msg = format!("JWTError: '{}'", e);
            error!("error: token not extracted: {}", err_msg);
            ErrorHandlingUtils::unauthorized_error(&err_msg)
        })?;
        let user_id = UserID::from_str(&claims.user_id).map_err(|e| {
            let err_msg = format!("'{}'", e.message);
            ErrorHandlingUtils::client_error(&err_msg, None)
        })?;
        let user_role = UserRole::from_str(claims.role.as_str()).map_err(|e| {
            let err_msg = format!("'{}'", e);
            ErrorHandlingUtils::client_error(&err_msg, None)
        })?;
        Ok((user_id, user_role))
    }
}
