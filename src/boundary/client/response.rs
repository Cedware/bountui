use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct ListResponse<T> {
    pub items: Option<Vec<T>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ItemResponse<T> {
    pub item: T,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ApiError {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum ErrorResponse {
    Cli {
        error: String,
    },
    Api {
        status_code: u16,
        api_error: ApiError,
    },
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AuthenticateResponse {
    pub attributes: AuthenticateAttributes,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AuthenticateAttributes {
    pub id: String,
    pub user_id: String,
    pub token: String,
    pub expiration_time: DateTime<Utc>,
}
