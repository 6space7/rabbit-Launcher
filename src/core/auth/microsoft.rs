use super::Account;
use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::info;

const MS_DEVICE_CODE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBOX_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_AUTH_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

// Microsoft Azure AD app client ID for public Minecraft launchers
const CLIENT_ID: &str = "00000000402b5328";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    pub token_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XboxAuthResponse {
    #[serde(rename = "Token")]
    pub token: String,
    #[serde(rename = "DisplayClaims")]
    pub display_claims: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftAuthResponse {
    pub access_token: String,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub skins: Vec<SkinInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinInfo {
    pub url: Option<String>,
    pub variant: Option<String>,
}

/// Step 1: Request device code from Microsoft
pub async fn request_device_code(client: &Client) -> Result<DeviceCodeResponse> {
    let params = [
        ("client_id", CLIENT_ID),
        ("scope", "XboxLive.signin offline_access"),
    ];

    let resp: DeviceCodeResponse = client
        .post(MS_DEVICE_CODE_URL)
        .form(&params)
        .send()
        .await?
        .json()
        .await?;

    Ok(resp)
}

/// Step 2: Poll for Microsoft token (user enters code in browser)
pub async fn poll_for_token(
    client: &Client,
    device_code: &str,
    interval: u64,
) -> Result<TokenResponse> {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(interval)).await;

        let params = [
            ("client_id", CLIENT_ID),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("device_code", device_code),
        ];

        let resp = client.post(MS_TOKEN_URL).form(&params).send().await?;
        let body: serde_json::Value = resp.json().await?;

        if let Some(error) = body.get("error").and_then(|e| e.as_str()) {
            match error {
                "authorization_pending" => continue,
                "slow_down" => {
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    continue;
                }
                "expired_token" => anyhow::bail!("Device code expired. Please try again."),
                "authorization_declined" => anyhow::bail!("Authorization was declined."),
                _ => anyhow::bail!("Auth error: {}", error),
            }
        }

        let token: TokenResponse = serde_json::from_value(body)?;
        return Ok(token);
    }
}

/// Step 3: Authenticate with Xbox Live
pub async fn xbox_authenticate(client: &Client, ms_token: &str) -> Result<XboxAuthResponse> {
    let body = serde_json::json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={}", ms_token)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });

    let resp: XboxAuthResponse = client
        .post(XBOX_AUTH_URL)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await?
        .json()
        .await?;

    Ok(resp)
}

/// Step 4: Get XSTS token
pub async fn xsts_authenticate(client: &Client, xbox_token: &str) -> Result<XboxAuthResponse> {
    let body = serde_json::json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbox_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });

    let resp = client
        .post(XSTS_AUTH_URL)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let body_text = resp.text().await?;

    if !status.is_success() {
        if body_text.contains("2148916233") {
            anyhow::bail!("This Microsoft account does not have an Xbox account. Please create one first.");
        } else if body_text.contains("2148916238") {
            anyhow::bail!("This account belongs to someone under 18 and needs to be added to a Family by an adult.");
        }
        anyhow::bail!("XSTS authentication failed: {}", body_text);
    }

    let xsts: XboxAuthResponse = serde_json::from_str(&body_text)?;
    Ok(xsts)
}

/// Step 5: Get Minecraft access token
pub async fn minecraft_authenticate(
    client: &Client,
    xsts_token: &str,
    user_hash: &str,
) -> Result<MinecraftAuthResponse> {
    let body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={};{}", user_hash, xsts_token)
    });

    let resp: MinecraftAuthResponse = client
        .post(MC_AUTH_URL)
        .json(&body)
        .send()
        .await?
        .json()
        .await?;

    Ok(resp)
}

/// Step 6: Get Minecraft profile (username, UUID, skin)
pub async fn get_minecraft_profile(
    client: &Client,
    mc_token: &str,
) -> Result<MinecraftProfile> {
    let resp = client
        .get(MC_PROFILE_URL)
        .header("Authorization", format!("Bearer {}", mc_token))
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("This Microsoft account does not own Minecraft Java Edition.");
    }

    let profile: MinecraftProfile = resp.json().await?;
    Ok(profile)
}

/// Full authentication flow: MS token -> Xbox -> XSTS -> Minecraft
pub async fn complete_auth_flow(client: &Client, ms_token: &TokenResponse) -> Result<Account> {
    info!("Authenticating with Xbox Live...");
    let xbox = xbox_authenticate(client, &ms_token.access_token).await?;

    let user_hash = xbox
        .display_claims
        .get("xui")
        .and_then(|x| x.as_array())
        .and_then(|a| a.first())
        .and_then(|o| o.get("uhs"))
        .and_then(|u| u.as_str())
        .ok_or_else(|| anyhow::anyhow!("Failed to get Xbox user hash"))?
        .to_string();

    info!("Getting XSTS token...");
    let xsts = xsts_authenticate(client, &xbox.token).await?;

    info!("Authenticating with Minecraft...");
    let mc_auth = minecraft_authenticate(client, &xsts.token, &user_hash).await?;

    info!("Getting Minecraft profile...");
    let profile = get_minecraft_profile(client, &mc_auth.access_token).await?;

    let skin_url = profile
        .skins
        .first()
        .and_then(|s| s.url.clone());

    let expires_at = chrono::Utc::now().timestamp() + mc_auth.expires_in as i64;

    Ok(Account {
        username: profile.name,
        uuid: profile.id,
        access_token: Some(mc_auth.access_token),
        refresh_token: ms_token.refresh_token.clone(),
        is_microsoft: true,
        skin_url,
        token_expires_at: Some(expires_at),
    })
}

/// Refresh an expired Microsoft token
pub async fn refresh_token(client: &Client, refresh_token: &str) -> Result<TokenResponse> {
    let params = [
        ("client_id", CLIENT_ID),
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("scope", "XboxLive.signin offline_access"),
    ];

    let resp: TokenResponse = client
        .post(MS_TOKEN_URL)
        .form(&params)
        .send()
        .await?
        .json()
        .await?;

    Ok(resp)
}
