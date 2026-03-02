use super::Account;
use uuid::Uuid;

/// Create an offline (cracked) account
pub fn create_offline_account(username: &str) -> Account {
    // Generate a consistent UUID from the username (v3 UUID with offline player namespace)
    let uuid = Uuid::new_v3(
        &Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{}", username).as_bytes(),
    );

    Account {
        username: username.to_string(),
        uuid: uuid.to_string().replace('-', ""),
        access_token: Some("0".to_string()),
        refresh_token: None,
        is_microsoft: false,
        skin_url: None,
        token_expires_at: None,
    }
}
