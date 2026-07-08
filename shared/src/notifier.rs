// use serde::{Deserialize, Serialize};
// use std::collections::HashMap;

// #[derive(Clone)]
// pub struct NotificationClient {
//     notification_url: String,
//     auth_url: String,
//     http_client: reqwest::Client,
// }

// #[derive(Debug, Serialize)]
// struct NotifyRequest {
//     recipient_email: String,
//     recipient_name: Option<String>,
//     notification_type: String,
//     template_data: Option<serde_json::Value>,
//     custom_subject: Option<String>,
//     custom_body: Option<String>,
// }

// #[derive(Debug, Deserialize)]
// struct UserInfo {
//     email: String,
//     first_name: String,
//     last_name: String,
// }

// impl NotificationClient {
//     pub fn from_env() -> Self {
//         let notification_url = std::env::var("NOTIFICATION_SERVICE_URL")
//             .unwrap_or_else(|_| "http://127.0.0.1:8005".to_string());
//         let auth_url = std::env::var("AUTH_SERVICE_URL")
//             .unwrap_or_else(|_| "http://127.0.0.1:8001".to_string());
//         Self {
//             notification_url: notification_url.trim_end_matches('/').to_string(),
//             auth_url: auth_url.trim_end_matches('/').to_string(),
//             http_client: reqwest::Client::new(),
//         }
//     }

//     pub async fn send_to_user(
//         &self,
//         user_id: &uuid::Uuid,
//         notification_type: &str,
//         template_data: HashMap<String, String>,
//     ) {
//         let url = format!("{}/api/auth/users/{}", self.auth_url, user_id);
//         let client = self.http_client.clone();
//         let notif_url = format!("{}/api/notifications", self.notification_url);
//         let ntype = notification_type.to_string();

//         tokio::spawn(async move {
//             let user_info = match client.get(&url).send().await {
//                 Ok(resp) if resp.status().is_success() => resp.json::<UserInfo>().await.ok(),
//                 _ => { tracing::warn!("Could not resolve user for notification"); return; }
//             };
//             if let Some(user) = user_info {
//                 let mut data = template_data;
//                 data.entry("recipient_name".to_string())
//                     .or_insert_with(|| format!("{} {}", user.first_name, user.last_name));
//                 let request = NotifyRequest {
//                     recipient_email: user.email.clone(),
//                     recipient_name: Some(format!("{} {}", user.first_name, user.last_name)),
//                     notification_type: ntype.clone(),
//                     template_data: Some(serde_json::to_value(&data).unwrap_or_default()),
//                     custom_subject: None, custom_body: None,
//                 };
//                 match client.post(&notif_url).json(&request).send().await {
//                     Ok(resp) if resp.status().is_success() => tracing::info!("Notification sent: {} -> {}", ntype, user.email),
//                     _ => tracing::warn!("Failed to send notification {}", ntype),
//                 }
//             }
//         });
//     }

//     pub fn data() -> HashMap<String, String> { HashMap::new() }
// }

// pub trait DataMapExt {
//     fn add(self, key: &str, value: &str) -> Self;
// }

// impl DataMapExt for HashMap<String, String> {
//     fn add(self, key: &str, value: &str) -> Self {
//         let mut map = self;
//         map.insert(key.to_string(), value.to_string());
//         map
//     }
// }
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{Claims, UserRole};

#[derive(Clone)]
pub struct NotificationClient {
    notification_url: String,
    auth_url: String,
    jwt_secret: String,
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
        let jwt_secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev-secret-key".to_string());
        Self {
            notification_url: notification_url.trim_end_matches('/').to_string(),
            auth_url: auth_url.trim_end_matches('/').to_string(),
            jwt_secret,
            http_client: reqwest::Client::new(),
        }
    }

    /// Kratkotrajni "servisni" token da notification-service prihvati poziv
    /// (send_notification handler zahteva validan AuthUser).
    fn service_token(&self) -> Option<String> {
        Claims::new(
            Uuid::nil(),
            "service@rentmanager.internal".to_string(),
            UserRole::SystemAdmin,
            &self.jwt_secret,
        )
        .ok()
    }

    /// Šalje notifikaciju na proizvoljnu/fiksnu email adresu (ne mora postojati u bazi).
    pub async fn send_notification(
        &self,
        recipient_email: &str,
        recipient_name: Option<&str>,
        notification_type: &str,
        template_data: HashMap<String, String>,
    ) {
        let notif_url = format!("{}/api/notifications", self.notification_url);
        let client = self.http_client.clone();
        let token = self.service_token();
        let request = NotifyRequest {
            recipient_email: recipient_email.to_string(),
            recipient_name: recipient_name.map(|s| s.to_string()),
            notification_type: notification_type.to_string(),
            template_data: Some(serde_json::to_value(&template_data).unwrap_or_default()),
            custom_subject: None,
            custom_body: None,
        };
        let ntype = notification_type.to_string();
        let email = recipient_email.to_string();

        tokio::spawn(async move {
            let Some(token) = token else {
                tracing::warn!("Could not create service token, skipping notification {}", ntype);
                return;
            };
            match client.post(&notif_url).bearer_auth(token).json(&request).send().await {
                Ok(resp) if resp.status().is_success() => {
                    tracing::info!("Notification sent: {} -> {}", ntype, email)
                }
                Ok(resp) => tracing::warn!(
                    "Notification service returned status {} for {}", resp.status(), ntype
                ),
                Err(e) => tracing::warn!("Failed to send notification {}: {:?}", ntype, e),
            }
        });
    }

    /// Šalje notifikaciju korisniku čiji email dohvata iz auth-service po user_id.
    pub async fn send_to_user(
        &self,
        user_id: &Uuid,
        notification_type: &str,
        template_data: HashMap<String, String>,
    ) {
        let url = format!("{}/api/auth/internal/users/{}", self.auth_url, user_id);
        let client = self.http_client.clone();
        let notif_url = format!("{}/api/notifications", self.notification_url);
        let ntype = notification_type.to_string();
        let token = self.service_token();

        tokio::spawn(async move {
            let user_info = match client.get(&url).send().await {
                Ok(resp) if resp.status().is_success() => resp.json::<UserInfo>().await.ok(),
                _ => { tracing::warn!("Could not resolve user for notification"); return; }
            };
            let Some(user) = user_info else { return; };
            let Some(token) = token else {
                tracing::warn!("Could not create service token, skipping notification {}", ntype);
                return;
            };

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
            match client.post(&notif_url).bearer_auth(token).json(&request).send().await {
                Ok(resp) if resp.status().is_success() => tracing::info!("Notification sent: {} -> {}", ntype, user.email),
                _ => tracing::warn!("Failed to send notification {}", ntype),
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