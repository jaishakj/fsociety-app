//! Typed client for the deployed Fsociety API. All request paths match the web client.

use chrono::{DateTime, Utc};
use reqwest::blocking::{Client as HttpClient, RequestBuilder, Response};
use reqwest::Method;
use rust_decimal::Decimal;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;

pub const DEFAULT_BASE_URL: &str = "https://api-fsociety.vercel.app/api/v1";

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network request failed: {0}")]
    Network(#[from] reqwest::Error),
    #[error("API returned HTTP {status}: {detail}")]
    Http { status: u16, detail: String },
    #[error("secure token storage failed: {0}")]
    SecureStorage(String),
    #[error("response decoding failed: {0}")]
    Decode(#[from] serde_json::Error),
}

fn error_response(response: Response) -> ApiError {
    let status = response.status().as_u16();
    let body = response.text().unwrap_or_default();
    let detail = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|value| value.get("detail").cloned())
        .map(|value| value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string()))
        .unwrap_or(body);
    ApiError::Http { status, detail }
}

fn parse<T: DeserializeOwned>(response: Response) -> Result<T, ApiError> {
    if !response.status().is_success() {
        return Err(error_response(response));
    }
    Ok(response.json()?)
}

#[derive(Clone)]
pub struct ApiClient {
    base_url: Arc<str>,
    http: HttpClient,
    access_token: Arc<Mutex<Option<String>>>,
}

impl ApiClient {
    pub fn new(base_url: Option<&str>) -> Result<Self, ApiError> {
        let base = base_url
            .or_else(|| option_env!("FSOCIETY_API_URL"))
            .unwrap_or(DEFAULT_BASE_URL)
            .trim_end_matches('/');
        let http = HttpClient::builder()
            .connect_timeout(std::time::Duration::from_secs(12))
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        Ok(Self {
            base_url: Arc::from(base),
            http,
            access_token: Arc::new(Mutex::new(None)),
        })
    }

    fn request(&self, method: Method, path: &str, bearer: bool) -> RequestBuilder {
        let url = format!("{}{path}", self.base_url);
        let request = self.http.request(method, url);
        if bearer {
            if let Some(token) = self.access_token.lock().ok().and_then(|value| value.clone()) {
                return request.bearer_auth(token);
            }
        }
        request
    }

    fn get<T: DeserializeOwned>(&self, path: &str, bearer: bool) -> Result<T, ApiError> {
        parse(self.request(Method::GET, path, bearer).send()?)
    }

    fn post<B: Serialize + ?Sized, T: DeserializeOwned>(&self, path: &str, body: &B, bearer: bool) -> Result<T, ApiError> {
        parse(self.request(Method::POST, path, bearer).json(body).send()?)
    }

    fn post_empty(&self, path: &str, bearer: bool) -> Result<(), ApiError> {
        let response = self.request(Method::POST, path, bearer).send()?;
        if response.status().is_success() { Ok(()) } else { Err(error_response(response)) }
    }

    fn put<B: Serialize + ?Sized, T: DeserializeOwned>(&self, path: &str, body: &B, bearer: bool) -> Result<T, ApiError> {
        parse(self.request(Method::PUT, path, bearer).json(body).send()?)
    }

    fn delete_empty(&self, path: &str, bearer: bool) -> Result<(), ApiError> {
        let response = self.request(Method::DELETE, path, bearer).send()?;
        if response.status().is_success() { Ok(()) } else { Err(error_response(response)) }
    }

    pub fn set_access_token(&self, token: Option<String>) {
        if let Ok(mut current) = self.access_token.lock() { *current = token; }
    }

    pub fn products(&self, filters: &ProductFilters) -> Result<ProductListResponse, ApiError> {
        let mut request = self.request(Method::GET, "/products", false);
        let mut pairs = Vec::<(&str, String)>::new();
        if let Some(value) = filters.page { pairs.push(("page", value.to_string())); }
        if let Some(value) = filters.page_size { pairs.push(("page_size", value.to_string())); }
        if let Some(value) = filters.category.as_deref() { pairs.push(("category", value.to_owned())); }
        if let Some(value) = filters.q.as_deref() { pairs.push(("q", value.to_owned())); }
        if let Some(value) = filters.min_price { pairs.push(("min_price", value.to_string())); }
        if let Some(value) = filters.max_price { pairs.push(("max_price", value.to_string())); }
        if let Some(value) = filters.sort.as_deref() { pairs.push(("sort", value.to_owned())); }
        request = request.query(&pairs);
        parse(request.send()?)
    }

    pub fn product(&self, slug: &str) -> Result<Product, ApiError> { self.get(&format!("/products/{slug}"), false) }
    pub fn categories(&self) -> Result<Vec<Category>, ApiError> { self.get("/products/categories", false) }
    pub fn topics(&self) -> Result<Vec<Domain>, ApiError> { self.get("/reality/topics", false) }

    pub fn concepts(&self, filters: &ConceptFilters) -> Result<ConceptListResponse, ApiError> {
        let pairs = [
            filters.page.map(|v| ("page", v.to_string())),
            filters.page_size.map(|v| ("page_size", v.to_string())),
            filters.domain.as_ref().map(|v| ("domain", v.clone())),
            filters.difficulty.as_ref().map(|v| ("difficulty", v.clone())),
            filters.q.as_ref().map(|v| ("q", v.clone())),
        ];
        let query: Vec<_> = pairs.into_iter().flatten().collect();
        parse(self.request(Method::GET, "/reality/concepts", false).query(&query).send()?)
    }

    pub fn concept(&self, slug: &str) -> Result<Concept, ApiError> { self.get(&format!("/reality/concepts/{slug}"), false) }
    pub fn related_concepts(&self, slug: &str) -> Result<Vec<ConceptRelation>, ApiError> { self.get(&format!("/reality/concepts/{slug}/related"), false) }

    pub fn register(&self, input: &RegisterRequest) -> Result<User, ApiError> { self.post("/auth/register", input, false) }
    pub fn login(&self, input: &LoginRequest) -> Result<TokenPair, ApiError> { self.post("/auth/login", input, false) }
    pub fn refresh(&self, refresh_token: &str) -> Result<TokenPair, ApiError> {
        #[derive(Serialize)] struct Body<'a> { refresh_token: &'a str }
        self.post("/auth/refresh", &Body { refresh_token }, false)
    }
    pub fn me(&self) -> Result<User, ApiError> { self.get("/auth/me", true) }
    pub fn logout(&self) -> Result<(), ApiError> { self.post_empty("/auth/logout", true) }
    pub fn shipping_profile(&self) -> Result<ShippingProfile, ApiError> { self.get("/account/profile", true) }
    pub fn save_shipping_profile(&self, input: &ShippingProfile) -> Result<ShippingProfile, ApiError> { self.put("/account/profile", input, true) }

    pub fn quote(&self, input: &CartQuoteRequest) -> Result<CartQuote, ApiError> { self.post("/cart/merchandise-quote", input, false) }
    pub fn customer_cart(&self) -> Result<CustomerCart, ApiError> { self.get("/cart", true) }
    pub fn replace_customer_cart(&self, input: &ReplaceCartRequest) -> Result<CustomerCart, ApiError> { self.put("/cart", input, true) }
    pub fn clear_customer_cart(&self) -> Result<(), ApiError> { self.delete_empty("/cart", true) }
}

/// Customer session handling with one serialized refresh path and a 30-second
/// expiry skew, mirroring the web client's auth provider.
pub struct AuthSession {
    api: ApiClient,
    secure_store: SecureTokenStore,
    cached: Mutex<Option<StoredSession>>,
    refresh_gate: Mutex<()>,
}

impl AuthSession {
    pub fn new(api: ApiClient) -> Result<Self, ApiError> {
        let secure_store = SecureTokenStore;
        let cached = secure_store.load()?;
        if let Some(session) = &cached {
            api.set_access_token(Some(session.tokens.access_token.clone()));
        }
        Ok(Self { api, secure_store, cached: Mutex::new(cached), refresh_gate: Mutex::new(()) })
    }

    fn persist(&self, tokens: TokenPair) -> Result<(), ApiError> {
        let expires_at = Utc::now() + chrono::Duration::seconds(tokens.expires_in.min(i64::MAX as u64) as i64);
        let session = StoredSession { tokens, expires_at };
        self.secure_store.save(&session)?;
        self.api.set_access_token(Some(session.tokens.access_token.clone()));
        *self.cached.lock().map_err(|_| ApiError::SecureStorage("session lock poisoned".into()))? = Some(session);
        Ok(())
    }

    pub fn sign_in(&self, email: &str, password: &str) -> Result<User, ApiError> {
        let email = normalize_email(email);
        let tokens = self.api.login(&LoginRequest { email, password: password.to_owned() })?;
        self.persist(tokens)?;
        self.api.me()
    }

    pub fn sign_up(&self, email: &str, password: &str, display_name: Option<String>) -> Result<User, ApiError> {
        let email = normalize_email(email);
        let user = self.api.register(&RegisterRequest { email: email.clone(), password: password.to_owned(), display_name })?;
        let tokens = self.api.login(&LoginRequest { email, password: password.to_owned() })?;
        self.persist(tokens)?;
        Ok(user)
    }

    pub fn get_token(&self) -> Result<Option<String>, ApiError> {
        let _refresh_guard = self.refresh_gate.lock().map_err(|_| ApiError::SecureStorage("refresh lock poisoned".into()))?;
        let mut current = self.cached.lock().map_err(|_| ApiError::SecureStorage("session lock poisoned".into()))?;
        if current.is_none() {
            *current = self.secure_store.load()?;
        }
        let Some(session) = current.as_ref() else { return Ok(None) };
        if session.expires_at > Utc::now() + chrono::Duration::seconds(30) {
            let token = session.tokens.access_token.clone();
            self.api.set_access_token(Some(token.clone()));
            return Ok(Some(token));
        }
        let refreshed = match self.api.refresh(&session.tokens.refresh_token) {
            Ok(tokens) => tokens,
            Err(error) => {
                current.take();
                self.api.set_access_token(None);
                self.secure_store.clear()?;
                let _ = error;
                return Ok(None);
            }
        };
        let expires_at = Utc::now() + chrono::Duration::seconds(refreshed.expires_in.min(i64::MAX as u64) as i64);
        let next = StoredSession { tokens: refreshed, expires_at };
        self.secure_store.save(&next)?;
        self.api.set_access_token(Some(next.tokens.access_token.clone()));
        let token = next.tokens.access_token.clone();
        *current = Some(next);
        Ok(Some(token))
    }

    pub fn sign_out(&self) -> Result<(), ApiError> {
        let remote_result = match self.get_token() {
            Ok(Some(_)) => self.api.logout(),
            Ok(None) => Ok(()),
            Err(error) => Err(error),
        };
        self.api.set_access_token(None);
        if let Ok(mut cached) = self.cached.lock() { *cached = None; }
        let clear_result = self.secure_store.clear();
        clear_result?;
        remote_result
    }
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ProductFilters {
    pub page: Option<u32>, pub page_size: Option<u32>, pub category: Option<String>, pub q: Option<String>,
    pub min_price: Option<f64>, pub max_price: Option<f64>, pub sort: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ConceptFilters {
    pub page: Option<u32>, pub page_size: Option<u32>, pub domain: Option<String>, pub difficulty: Option<String>, pub q: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Category { pub id: String, pub name: String, pub slug: String }

#[derive(Clone, Debug, Deserialize)]
pub struct ProductImage { pub id: String, pub url: String, pub alt: Option<String>, pub position: i32 }

#[derive(Clone, Debug, Deserialize)]
pub struct ProductVariant { pub id: String, pub size: ProductSize, pub sku: String, pub stock: u32, pub active: bool }

#[derive(Clone, Debug, Deserialize)]
pub struct Product { pub id: String, pub name: String, pub slug: String, pub description: Option<String>, pub price: Decimal, pub currency: String, pub stock: u32, pub status: String, pub category: Category, pub images: Vec<ProductImage>, #[serde(default)] pub variants: Vec<ProductVariant> }

#[derive(Clone, Debug, Deserialize)]
pub struct ProductListResponse { pub items: Vec<Product>, pub total: u64, pub page: u32, pub page_size: u32 }

#[derive(Clone, Debug, Deserialize)]
pub struct Domain { pub id: String, pub name: String, pub slug: String, pub description: Option<String> }

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptSummary { pub id: String, pub slug: String, pub title: String, pub summary: String, pub difficulty: String, pub evidence_level: String, pub estimated_reading_minutes: u32, pub domain: Domain }

#[derive(Clone, Debug, Deserialize)]
pub struct ContentSection { pub r#type: String, pub title: String, pub content: String }

#[derive(Clone, Debug, Deserialize)]
pub struct Source { pub id: String, pub title: String, pub url: Option<String>, pub citation: Option<String> }

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptSource { pub section_type: Option<String>, pub source: Source }

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptRelation { pub relation_type: String, pub concept: ConceptSummary }

#[derive(Clone, Debug, Deserialize)]
pub struct Concept { pub id: String, pub slug: String, pub title: String, pub summary: String, pub domain: Domain, pub difficulty: String, pub evidence_level: String, pub estimated_reading_minutes: u32, pub status: String, pub sections: Vec<ContentSection>, pub tags: Vec<String>, pub sources: Vec<ConceptSource> }

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptListResponse { pub items: Vec<ConceptSummary>, pub total: u64, pub page: u32, pub page_size: u32 }

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProductSize { Xs, S, M, L, Xl, Xxl }

#[derive(Clone, Debug, Deserialize)]
pub struct User { pub id: String, pub email: String, pub display_name: Option<String>, pub roles: Vec<String> }

#[derive(Clone, Debug, Serialize)]
pub struct RegisterRequest { pub email: String, pub password: String, #[serde(skip_serializing_if = "Option::is_none")] pub display_name: Option<String> }

#[derive(Clone, Debug, Serialize)]
pub struct LoginRequest { pub email: String, pub password: String }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TokenPair { pub access_token: String, pub refresh_token: String, pub expires_in: u64, pub token_type: String }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoredSession { pub tokens: TokenPair, pub expires_at: DateTime<Utc> }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShippingProfile { pub phone_number: String, pub address_line_1: String, pub address_line_2: Option<String>, pub city: String, pub state_or_region: String, pub postal_code: String, pub country: String }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct QuoteLineRequest { pub product_id: String, pub quantity: u32, pub size: Option<ProductSize> }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CartQuoteRequest { pub items: Vec<QuoteLineRequest> }

#[derive(Clone, Debug, Deserialize)]
pub struct QuoteLine { pub product_id: String, pub name: String, pub quantity: u32, pub size: Option<ProductSize>, pub unit_price: Decimal, pub line_subtotal: Decimal }

#[derive(Clone, Debug, Deserialize)]
pub struct CartQuote { pub currency: String, pub items: Vec<QuoteLine>, pub merchandise_subtotal: Decimal }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ReplaceCartLine { pub product_id: String, pub quantity: u32, pub size: Option<ProductSize> }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ReplaceCartRequest { pub items: Vec<ReplaceCartLine> }

#[derive(Clone, Debug, Deserialize)]
pub struct CustomerCartLine { pub id: String, pub product_id: String, pub name: String, pub slug: String, pub category_slug: String, pub category_name: String, pub quantity: u32, pub size: Option<ProductSize>, pub unit_price: Decimal, pub currency: String, pub image_url: Option<String>, pub is_available: bool }

#[derive(Clone, Debug, Deserialize)]
pub struct CustomerCart { pub cart_id: Option<String>, pub updated_at: Option<DateTime<Utc>>, pub items: Vec<CustomerCartLine> }

#[derive(Default)]
pub struct SecureTokenStore;

impl SecureTokenStore {
    #[cfg(target_os = "android")]
    fn entry() -> Result<keyring::Entry, ApiError> {
        use std::collections::HashMap;
        keyring::cli::use_android_native_store(&HashMap::<&str, &str>::new())
            .map_err(|error| ApiError::SecureStorage(error.to_string()))?;
        keyring::Entry::new("fsociety.customer.session.v1", "customer")
            .map_err(|error| ApiError::SecureStorage(error.to_string()))
    }

    #[cfg(target_os = "android")]
    pub fn save(&self, session: &StoredSession) -> Result<(), ApiError> {
        let raw = serde_json::to_string(session)?;
        Self::entry()?.set_password(&raw).map_err(|error| ApiError::SecureStorage(error.to_string()))
    }

    #[cfg(target_os = "android")]
    pub fn load(&self) -> Result<Option<StoredSession>, ApiError> {
        match Self::entry()?.get_password() {
            Ok(raw) => Ok(Some(serde_json::from_str(&raw)?)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(ApiError::SecureStorage(error.to_string())),
        }
    }

    #[cfg(target_os = "android")]
    pub fn clear(&self) -> Result<(), ApiError> {
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(ApiError::SecureStorage(error.to_string())),
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn save(&self, _session: &StoredSession) -> Result<(), ApiError> {
        Err(ApiError::SecureStorage("Android Keystore is unavailable on this host".into()))
    }

    #[cfg(not(target_os = "android"))]
    pub fn load(&self) -> Result<Option<StoredSession>, ApiError> { Ok(None) }

    #[cfg(not(target_os = "android"))]
    pub fn clear(&self) -> Result<(), ApiError> { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_uses_server_default_and_removes_trailing_slash() {
        let default = ApiClient::new(None).unwrap();
        assert_eq!(&*default.base_url, DEFAULT_BASE_URL);
        let custom = ApiClient::new(Some("https://example.test/api/v1/")).unwrap();
        assert_eq!(&*custom.base_url, "https://example.test/api/v1");
    }

    #[test]
    fn user_payload_matches_auth_schema() {
        let request = RegisterRequest { email: "a@example.com".into(), password: "a-long-password".into(), display_name: None };
        let json = serde_json::to_value(request).unwrap();
        assert_eq!(json["email"], "a@example.com");
        assert!(json.get("display_name").is_none());
    }

    #[test]
    fn cart_quote_size_uses_backend_field_name() {
        let request = CartQuoteRequest { items: vec![QuoteLineRequest { product_id: "uuid".into(), quantity: 2, size: Some(ProductSize::Xl) }] };
        let json = serde_json::to_value(request).unwrap();
        assert_eq!(json["items"][0]["size"], "XL");
        assert_eq!(json["items"][0]["product_id"], "uuid");
    }

    #[test]
    fn email_normalization_matches_web_client() {
        assert_eq!(normalize_email("  Person@Example.COM "), "person@example.com");
    }
}
