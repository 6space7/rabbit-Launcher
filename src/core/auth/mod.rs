pub mod microsoft;
pub mod offline;

use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    pub uuid: String,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub is_microsoft: bool,
    pub skin_url: Option<String>,
    #[serde(default)]
    pub token_expires_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_uuid: Option<String>,
}

impl AccountStore {
    pub fn load() -> Result<Self> {
        let path = crate::utils::paths::accounts_file();
        if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            let store: AccountStore = serde_json::from_str(&data)?;
            Ok(store)
        } else {
            Ok(AccountStore::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = crate::utils::paths::accounts_file();
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, data)?;
        Ok(())
    }

    pub fn add_account(&mut self, account: Account) {
        // Remove existing account with same UUID
        self.accounts.retain(|a| a.uuid != account.uuid);
        let uuid = account.uuid.clone();
        self.accounts.push(account);
        self.active_uuid = Some(uuid);
    }

    pub fn remove_account(&mut self, uuid: &str) {
        self.accounts.retain(|a| a.uuid != uuid);
        if self.active_uuid.as_deref() == Some(uuid) {
            self.active_uuid = self.accounts.first().map(|a| a.uuid.clone());
        }
    }

    pub fn active_account(&self) -> Option<&Account> {
        if let Some(ref uuid) = self.active_uuid {
            self.accounts.iter().find(|a| &a.uuid == uuid)
        } else {
            self.accounts.first()
        }
    }

    pub fn set_active(&mut self, uuid: &str) {
        if self.accounts.iter().any(|a| a.uuid == uuid) {
            self.active_uuid = Some(uuid.to_string());
        }
    }
}
