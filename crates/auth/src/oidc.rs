use serde::{Deserialize, Serialize};

use crate::AuthError;

/// OIDC client configuration.
#[derive(Debug, Clone)]
pub struct OidcConfig {
    /// The OIDC issuer URL (e.g. "https://accounts.google.com").
    pub issuer_url: String,
    /// OAuth2 client ID.
    pub client_id: String,
    /// OAuth2 client secret.
    pub client_secret: String,
    /// Redirect URI after authentication.
    pub redirect_uri: String,
    /// Scopes to request (e.g. ["openid", "profile", "email"]).
    pub scopes: Vec<String>,
}

/// OIDC discovery document (simplified).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcDiscovery {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub jwks_uri: String,
    pub end_session_endpoint: Option<String>,
}

/// OIDC token response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub id_token: Option<String>,
    pub refresh_token: Option<String>,
}

/// OIDC user info extracted from the ID token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcUserInfo {
    pub sub: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub picture: Option<String>,
    pub email_verified: Option<bool>,
}

/// OIDC client for authentication flows.
pub struct OidcClient {
    config: OidcConfig,
    discovery: Option<OidcDiscovery>,
    http_client: reqwest::Client,
}

impl OidcClient {
    /// Create a new OIDC client with the given configuration.
    pub fn new(config: OidcConfig) -> Self {
        Self {
            config,
            discovery: None,
            http_client: reqwest::Client::new(),
        }
    }

    /// Discover the OIDC endpoints from the issuer's well-known configuration.
    pub async fn discover(&mut self) -> Result<(), AuthError> {
        let url = format!(
            "{}/.well-known/openid-configuration",
            self.config.issuer_url.trim_end_matches('/')
        );

        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| AuthError::OidcError(format!("Discovery request failed: {e}")))?;

        let discovery: OidcDiscovery = response
            .json()
            .await
            .map_err(|e| AuthError::OidcError(format!("Failed to parse discovery document: {e}")))?;

        tracing::info!(issuer = %discovery.issuer, "OIDC discovery completed");
        self.discovery = Some(discovery);
        Ok(())
    }

    /// Generate the authorization URL for the OIDC auth code flow.
    pub fn authorization_url(&self, state: &str, nonce: &str) -> Result<String, AuthError> {
        let discovery = self
            .discovery
            .as_ref()
            .ok_or_else(|| AuthError::OidcError("Discovery not yet performed".into()))?;

        let scopes = self.config.scopes.join(" ");
        let url = format!(
            "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&nonce={}",
            discovery.authorization_endpoint,
            self.config.client_id,
            urlencoding::encode(&self.config.redirect_uri),
            urlencoding::encode(&scopes),
            state,
            nonce,
        );

        Ok(url)
    }

    /// Exchange an authorization code for tokens.
    pub async fn exchange_code(&self, code: &str) -> Result<OidcTokenResponse, AuthError> {
        let discovery = self
            .discovery
            .as_ref()
            .ok_or_else(|| AuthError::OidcError("Discovery not yet performed".into()))?;

        let response = self
            .http_client
            .post(&discovery.token_endpoint)
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", &self.config.redirect_uri),
                ("client_id", &self.config.client_id),
                ("client_secret", &self.config.client_secret),
            ])
            .send()
            .await
            .map_err(|e| AuthError::OidcError(format!("Token exchange request failed: {e}")))?;

        let token_response: OidcTokenResponse = response
            .json()
            .await
            .map_err(|e| AuthError::OidcError(format!("Failed to parse token response: {e}")))?;

        Ok(token_response)
    }

    /// Fetch user info from the OIDC provider.
    pub async fn fetch_user_info(&self, access_token: &str) -> Result<OidcUserInfo, AuthError> {
        let discovery = self
            .discovery
            .as_ref()
            .ok_or_else(|| AuthError::OidcError("Discovery not yet performed".into()))?;

        let response = self
            .http_client
            .get(&discovery.userinfo_endpoint)
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| AuthError::OidcError(format!("User info request failed: {e}")))?;

        let user_info: OidcUserInfo = response
            .json()
            .await
            .map_err(|e| AuthError::OidcError(format!("Failed to parse user info: {e}")))?;

        Ok(user_info)
    }
}

// Helper for URL encoding without adding a dependency
mod urlencoding {
    pub fn encode(s: &str) -> String {
        s.chars()
            .map(|c| match c {
                'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
                _ => format!("%{:02X}", c as u8),
            })
            .collect()
    }
}
