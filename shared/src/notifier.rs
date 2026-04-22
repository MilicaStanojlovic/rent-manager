use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone)]
pub struct NotificationClient {
    notification_url: String,
    auth_url: String,
    http_client: reqwest::Client,
}

#[derive(Debug, Serialize)]
struct NotifyRequest {
    recipient_email: String,
    recipient_name: Option<String>,
    notification_type: String,
    template_data: Option<serde_json::Value>,
    custom_subject: Option<String>,
    custom_body: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    email: String,
    first_name: String,
    last_name: String,
}

impl NotificationClient {
    pub fn from_env() -> Self {
        let notification_url = std::env::var("NOTIFICATION_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8005".to_string());
        let auth_url = std::env::var("AUTH_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8001".to_string());
        Self {
            notification_url: notification_url.trim_end_matches('/').to_string(),
            auth_url: auth_url.trim_end_matches('/').to_string(),
            http_client: reqwest::Client::new(),
        }
    }

    pub async fn send_to_user(
        &self,
        user_id: &uuid::Uuid,
        notification_type: &str,
        template_data: HashMap<String, String>,
    ) {
        let url = format!("{}/api/auth/users/{}", self.auth_url, user_id);
        let client = self.http_client.clone();
        let notif_url = format!("{}/api/notifications", self.notification_url);
        let ntype = notification_type.to_string();

        tokio::spawn(async move {
            let user_info = match client.get(&url).send().await {
                Ok(resp) if resp.status().is_success() => resp.json::<UserInfo>().await.ok(),
                _ => { tracing::warn!("Could not resolve user for notification"); return; }
            };
            if let Some(user) = user_info {
                let mut data = template_data;
                data.entry("recipient_name".to_string())
                    .or_insert_with(|| format!("{} {}", user.first_name, user.last_name));
                let request = NotifyRequest {
                    recipient_email: user.email.clone(),
                    recipient_name: Some(format!("{} {}", user.first_name, user.last_name)),
                    notification_type: ntype.clone(),
                    template_data: Some(serde_json::to_value(&data).unwrap_or_default()),
                    custom_subject: None, custom_body: None,
                };
                match client.post(&notif_url).json(&request).send().await {
                    Ok(resp) if resp.status().is_success() => tracing::info!("Notification sent: {} -> {}", ntype, user.email),
                    _ => tracing::warn!("Failed to send notification {}", ntype),
                }
            }
        });
    }

    pub fn data() -> HashMap<String, String> { HashMap::new() }
}

pub trait DataMapExt {
    fn add(self, key: &str, value: &str) -> Self;
}

impl DataMapExt for HashMap<String, String> {
    fn add(self, key: &str, value: &str) -> Self {
        let mut map = self;
        map.insert(key.to_string(), value.to_string());
        map
    }
}
