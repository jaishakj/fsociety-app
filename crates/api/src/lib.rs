//! Typed client for the deployed Fsociety API. All request paths match the web client.

use chrono::{DateTime, Utc};
use reqwest::blocking::{Client as HttpClient, RequestBuilder, Response};
use reqwest::Method;
use rust_decimal::Decimal;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{io::Read, net::IpAddr};
use thiserror::Error;

pub const DEFAULT_BASE_URL: &str = "https://api-fsociety.vercel.app/api/v1";
const READ_REQUEST_BUDGET: Duration = Duration::from_secs(8);
const WRITE_REQUEST_BUDGET: Duration = Duration::from_secs(15);
const MAX_API_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const MAX_ERROR_RESPONSE_BYTES: usize = 4 * 1024;
const MAX_ERROR_DETAIL_CHARS: usize = 512;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network request failed: {0}")]
    Network(#[from] reqwest::Error),
    #[error("API returned HTTP {status}: {detail}")]
    Http { status: u16, detail: String },
    #[error("secure token storage failed: {0}")]
    SecureStorage(String),
    #[error("API base URL must use HTTPS (HTTP is allowed only for loopback debug builds)")]
    InvalidBaseUrl,
    #[error("API response exceeded the 8 MiB response limit")]
    ResponseTooLarge,
    #[error("API response could not be read")]
    ResponseRead,
    #[error("response decoding failed: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("network request exceeded the 8-second read budget")]
    ReadTimeout,
    #[error("request path identifier is invalid")]
    InvalidIdentifier,
}

fn validate_slug(slug: &str) -> Result<&str, ApiError> {
    if slug.trim().is_empty()
        || slug == "."
        || slug.contains("..")
        || slug
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '/' | '\\' | '?' | '#' | '%'))
    {
        return Err(ApiError::InvalidIdentifier);
    }
    Ok(slug)
}

pub fn validate_pincode(pincode: &str) -> Result<String, ApiError> {
    let trimmed = pincode.trim();
    if trimmed.len() == 6 && trimmed.bytes().all(|b| b.is_ascii_digit()) {
        Ok(trimmed.to_owned())
    } else {
        Err(ApiError::InvalidIdentifier)
    }
}

pub fn validate_order_number(order_number: &str) -> Result<String, ApiError> {
    let trimmed = order_number.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || trimmed == "."
        || trimmed.contains("..")
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(ApiError::InvalidIdentifier);
    }
    Ok(trimmed.to_owned())
}

fn parse_optional_message(response: Response, fallback: &str) -> Result<MessageResponse, ApiError> {
    if !response.status().is_success() {
        return Err(error_response(response));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_API_RESPONSE_BYTES as u64)
    {
        return Err(ApiError::ResponseTooLarge);
    }
    let (body, exceeded) =
        read_bounded(response, MAX_API_RESPONSE_BYTES).map_err(|_| ApiError::ResponseRead)?;
    if exceeded {
        return Err(ApiError::ResponseTooLarge);
    }
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(MessageResponse {
            message: fallback.to_owned(),
        });
    }
    if let Ok(parsed) = serde_json::from_slice::<MessageResponse>(&body) {
        if !parsed.message.trim().is_empty() {
            return Ok(parsed);
        }
    }
    Ok(MessageResponse {
        message: fallback.to_owned(),
    })
}

fn read_bounded(reader: impl Read, max_bytes: usize) -> std::io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::with_capacity(max_bytes.saturating_add(1).min(64 * 1024));
    reader
        .take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    let exceeded = bytes.len() > max_bytes;
    bytes.truncate(max_bytes);
    Ok((bytes, exceeded))
}

fn error_detail(body: &[u8]) -> String {
    let message = serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("detail").cloned())
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string())
        })
        .unwrap_or_else(|| "The server returned an error response.".to_owned());
    let detail = message
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_ERROR_DETAIL_CHARS)
        .collect::<String>();
    if detail.is_empty() {
        "The server returned an error response.".to_owned()
    } else {
        detail
    }
}

fn error_response(response: Response) -> ApiError {
    let status = response.status().as_u16();
    let body = read_bounded(response, MAX_ERROR_RESPONSE_BYTES)
        .map(|(bytes, _)| bytes)
        .unwrap_or_default();
    let detail = error_detail(&body);
    ApiError::Http { status, detail }
}

fn parse<T: DeserializeOwned>(response: Response) -> Result<T, ApiError> {
    if !response.status().is_success() {
        return Err(error_response(response));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_API_RESPONSE_BYTES as u64)
    {
        return Err(ApiError::ResponseTooLarge);
    }
    let (body, exceeded) =
        read_bounded(response, MAX_API_RESPONSE_BYTES).map_err(|_| ApiError::ResponseRead)?;
    if exceeded {
        return Err(ApiError::ResponseTooLarge);
    }
    Ok(serde_json::from_slice(&body)?)
}

fn retry_delay(attempt: u32) -> Duration {
    let base_ms = match attempt {
        0 => 150_u64,
        _ => 400_u64,
    };
    let jitter_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_millis()
        % 101;
    Duration::from_millis(base_ms + u64::from(jitter_ms))
}

#[derive(Clone)]
pub struct ApiClient {
    base_url: Arc<str>,
    http: HttpClient,
    access_token: Arc<Mutex<Option<String>>>,
}

impl ApiClient {
    pub fn new(base_url: Option<&str>) -> Result<Self, ApiError> {
        let configured_base = base_url
            .or(option_env!("FSOCIETY_API_URL"))
            .unwrap_or(DEFAULT_BASE_URL);
        let parsed_base =
            reqwest::Url::parse(configured_base).map_err(|_| ApiError::InvalidBaseUrl)?;
        let host = parsed_base.host_str().ok_or(ApiError::InvalidBaseUrl)?;
        let normalized_host = host
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap_or(host);
        let is_loopback = host.eq_ignore_ascii_case("localhost")
            || host.to_ascii_lowercase().ends_with(".localhost")
            || normalized_host
                .parse::<IpAddr>()
                .is_ok_and(|address| match address {
                    IpAddr::V4(v4) => v4.is_loopback(),
                    IpAddr::V6(v6) => {
                        v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
                    }
                });
        let secure_transport = parsed_base.scheme() == "https"
            || (cfg!(debug_assertions) && parsed_base.scheme() == "http" && is_loopback);
        if !secure_transport
            || !parsed_base.username().is_empty()
            || parsed_base.password().is_some()
            || parsed_base.query().is_some()
            || parsed_base.fragment().is_some()
        {
            return Err(ApiError::InvalidBaseUrl);
        }
        let base = parsed_base.as_str().trim_end_matches('/').to_owned();
        let allowed_origin = parsed_base.origin();
        let http = HttpClient::builder()
            .connect_timeout(std::time::Duration::from_secs(12))
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::custom(move |attempt| {
                if attempt.previous().len() < 3 && attempt.url().origin() == allowed_origin {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()?;
        Ok(Self {
            base_url: Arc::from(base),
            http,
            access_token: Arc::new(Mutex::new(None)),
        })
    }

    fn segment_url(&self, segments: &[&str]) -> Result<reqwest::Url, ApiError> {
        let mut url = reqwest::Url::parse(&self.base_url).map_err(|_| ApiError::InvalidBaseUrl)?;
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| ApiError::InvalidBaseUrl)?;
            path.pop_if_empty();
            for segment in segments {
                path.push(segment);
            }
        }
        Ok(url)
    }

    fn with_bearer(&self, request: RequestBuilder, bearer: bool) -> RequestBuilder {
        if bearer {
            if let Some(token) = self
                .access_token
                .lock()
                .ok()
                .and_then(|value| value.clone())
            {
                return request.bearer_auth(token);
            }
        }
        request
    }

    fn request(&self, method: Method, path: &str, bearer: bool) -> RequestBuilder {
        let url = format!("{}{path}", self.base_url);
        self.with_bearer(self.http.request(method, url), bearer)
    }

    fn get<T: DeserializeOwned>(&self, path: &str, bearer: bool) -> Result<T, ApiError> {
        self.get_with_retry(|| self.request(Method::GET, path, bearer))
    }

    fn get_segments<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        bearer: bool,
    ) -> Result<T, ApiError> {
        let url = self.segment_url(segments)?;
        self.get_with_retry(|| {
            let request = self.http.request(Method::GET, url.clone());
            self.with_bearer(request, bearer)
        })
    }

    fn get_with_retry<T: DeserializeOwned>(
        &self,
        request: impl Fn() -> RequestBuilder,
    ) -> Result<T, ApiError> {
        let started = Instant::now();
        let mut last_result = None;
        for attempt in 0..=1_u32 {
            let remaining = READ_REQUEST_BUDGET.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                break;
            }
            let result = request().timeout(remaining).send();
            let retry = match &result {
                Ok(response) => response.status().is_server_error(),
                // Every failure here happened before a response was received.
                // GETs are idempotent, so retry one transient transport failure
                // or 5xx response with backoff inside the 8-second budget.
                Err(_) => true,
            };
            last_result = Some(result);
            if attempt == 0 && retry {
                let delay = retry_delay(attempt);
                if started.elapsed().saturating_add(delay) >= READ_REQUEST_BUDGET {
                    break;
                }
                std::thread::sleep(delay);
                continue;
            }
            break;
        }
        match last_result {
            Some(Ok(response)) => parse(response),
            Some(Err(error)) => Err(ApiError::Network(error)),
            None => Err(ApiError::ReadTimeout),
        }
    }

    fn post<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
        bearer: bool,
    ) -> Result<T, ApiError> {
        parse(
            self.request(Method::POST, path, bearer)
                .timeout(WRITE_REQUEST_BUDGET)
                .json(body)
                .send()?,
        )
    }

    fn post_segments<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        segments: &[&str],
        body: &B,
        bearer: bool,
    ) -> Result<T, ApiError> {
        let url = self.segment_url(segments)?;
        let request = self.http.request(Method::POST, url);
        parse(
            self.with_bearer(request, bearer)
                .timeout(WRITE_REQUEST_BUDGET)
                .json(body)
                .send()?,
        )
    }

    fn post_empty(&self, path: &str, bearer: bool) -> Result<(), ApiError> {
        let response = self
            .request(Method::POST, path, bearer)
            .timeout(WRITE_REQUEST_BUDGET)
            .send()?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(error_response(response))
        }
    }

    fn put<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
        bearer: bool,
    ) -> Result<T, ApiError> {
        parse(
            self.request(Method::PUT, path, bearer)
                .timeout(WRITE_REQUEST_BUDGET)
                .json(body)
                .send()?,
        )
    }

    pub fn set_access_token(&self, token: Option<String>) {
        if let Ok(mut current) = self.access_token.lock() {
            *current = token;
        }
    }

    pub fn products(&self, filters: &ProductFilters) -> Result<ProductListResponse, ApiError> {
        let mut pairs = Vec::<(&str, String)>::new();
        if let Some(value) = filters.page {
            pairs.push(("page", value.to_string()));
        }
        if let Some(value) = filters.page_size {
            pairs.push(("page_size", value.to_string()));
        }
        if let Some(value) = filters.category.as_deref() {
            pairs.push(("category", value.to_owned()));
        }
        if let Some(value) = filters.q.as_deref() {
            pairs.push(("q", value.to_owned()));
        }
        if let Some(value) = filters.min_price {
            pairs.push(("min_price", value.to_string()));
        }
        if let Some(value) = filters.max_price {
            pairs.push(("max_price", value.to_string()));
        }
        if let Some(value) = filters.sort.as_deref() {
            pairs.push(("sort", value.to_owned()));
        }
        self.get_with_retry(|| self.request(Method::GET, "/products", false).query(&pairs))
    }

    pub fn product(&self, slug: &str) -> Result<Product, ApiError> {
        let slug = validate_slug(slug)?;
        self.get_segments(&["products", slug], false)
    }
    pub fn categories(&self) -> Result<Vec<Category>, ApiError> {
        self.get("/products/categories", false)
    }
    pub fn topics(&self) -> Result<Vec<Domain>, ApiError> {
        self.get("/reality/topics", false)
    }

    pub fn concepts(&self, filters: &ConceptFilters) -> Result<ConceptListResponse, ApiError> {
        let pairs = [
            filters.page.map(|v| ("page", v.to_string())),
            filters.page_size.map(|v| ("page_size", v.to_string())),
            filters.domain.as_ref().map(|v| ("domain", v.clone())),
            filters
                .difficulty
                .as_ref()
                .map(|v| ("difficulty", v.clone())),
            filters.q.as_ref().map(|v| ("q", v.clone())),
        ];
        let query: Vec<_> = pairs.into_iter().flatten().collect();
        self.get_with_retry(|| {
            self.request(Method::GET, "/reality/concepts", false)
                .query(&query)
        })
    }

    pub fn concept(&self, slug: &str) -> Result<Concept, ApiError> {
        let slug = validate_slug(slug)?;
        self.get_segments(&["reality", "concepts", slug], false)
    }
    pub fn related_concepts(&self, slug: &str) -> Result<Vec<ConceptRelation>, ApiError> {
        let slug = validate_slug(slug)?;
        self.get_segments(&["reality", "concepts", slug, "related"], false)
    }

    pub fn register(&self, input: &RegisterRequest) -> Result<User, ApiError> {
        self.post("/auth/register", input, false)
    }
    pub fn login(&self, input: &LoginRequest) -> Result<TokenPair, ApiError> {
        self.post("/auth/login", input, false)
    }
    pub fn refresh(&self, refresh_token: &str) -> Result<TokenPair, ApiError> {
        #[derive(Serialize)]
        struct Body<'a> {
            refresh_token: &'a str,
        }
        self.post("/auth/refresh", &Body { refresh_token }, false)
    }
    pub fn me(&self) -> Result<User, ApiError> {
        self.get("/auth/me", true)
    }
    pub fn logout(&self) -> Result<(), ApiError> {
        self.post_empty("/auth/logout", true)
    }
    pub fn shipping_profile(&self) -> Result<ShippingProfile, ApiError> {
        self.get("/account/profile", true)
    }
    pub fn save_shipping_profile(
        &self,
        input: &ShippingProfile,
    ) -> Result<ShippingProfile, ApiError> {
        self.put("/account/profile", input, true)
    }

    pub fn serviceability(&self, pincode: &str) -> Result<ServiceabilityResponse, ApiError> {
        let pincode = validate_pincode(pincode)?;
        self.get_segments(&["products", "serviceability", &pincode], false)
    }

    pub fn validate_promo(
        &self,
        input: &PromoValidateRequest,
    ) -> Result<PromoValidateResponse, ApiError> {
        self.post("/orders/promo/validate", input, false)
    }

    pub fn create_order(
        &self,
        input: &OrderCreateRequest,
    ) -> Result<OrderCreateResponse, ApiError> {
        self.post("/orders", input, true)
    }

    pub fn get_order(&self, order_number: &str, email: &str) -> Result<OrderOut, ApiError> {
        let order_number = validate_order_number(order_number)?;
        let normalized_email = normalize_email(email);
        let url = self.segment_url(&["orders", &order_number])?;
        self.get_with_retry(|| {
            let request = self
                .http
                .request(Method::GET, url.clone())
                .query(&[("email", normalized_email.as_str())]);
            self.with_bearer(request, true)
        })
    }

    pub fn notify_me(&self, slug: &str, email: &str) -> Result<MessageResponse, ApiError> {
        let slug = validate_slug(slug)?;
        let body = NotifyMeRequest {
            email: normalize_email(email),
        };
        self.post_segments(&["products", slug, "notify-me"], &body, false)
    }

    pub fn forgot_password(&self, email: &str) -> Result<MessageResponse, ApiError> {
        let body = ForgotPasswordRequest {
            email: normalize_email(email),
        };
        let response = self
            .request(Method::POST, "/auth/forgot-password", false)
            .timeout(WRITE_REQUEST_BUDGET)
            .json(&body)
            .send()?;
        parse_optional_message(
            response,
            "If an account exists for this email, password reset instructions have been sent.",
        )
    }
}

/// Customer session handling with one serialized refresh path and a 30-second
/// expiry skew, mirroring the web client's auth provider.
pub struct AuthSession {
    api: ApiClient,
    secure_store: SecureTokenStore,
    cached: Mutex<Option<StoredSession>>,
    refresh_gate: Mutex<()>,
}

const MAX_TOKEN_TTL_SECS: u64 = 365 * 24 * 3600;

fn compute_token_expiry(now: DateTime<Utc>, expires_in: u64) -> DateTime<Utc> {
    let clamped = expires_in.min(MAX_TOKEN_TTL_SECS) as i64;
    let delta = chrono::Duration::try_seconds(clamped).unwrap_or_else(chrono::Duration::zero);
    now.checked_add_signed(delta).unwrap_or(now)
}

impl AuthSession {
    pub fn new(api: ApiClient) -> Result<Self, ApiError> {
        let secure_store = SecureTokenStore;
        let cached = secure_store.load()?;
        if let Some(session) = &cached {
            api.set_access_token(Some(session.tokens.access_token.clone()));
        }
        Ok(Self {
            api,
            secure_store,
            cached: Mutex::new(cached),
            refresh_gate: Mutex::new(()),
        })
    }

    fn persist(&self, tokens: TokenPair) -> Result<(), ApiError> {
        let expires_at = compute_token_expiry(Utc::now(), tokens.expires_in);
        let session = StoredSession { tokens, expires_at };
        self.secure_store.save(&session)?;
        self.api
            .set_access_token(Some(session.tokens.access_token.clone()));
        *self
            .cached
            .lock()
            .map_err(|_| ApiError::SecureStorage("session lock poisoned".into()))? = Some(session);
        Ok(())
    }

    pub fn sign_in(&self, email: &str, password: &str) -> Result<User, ApiError> {
        let email = normalize_email(email);
        let tokens = self.api.login(&LoginRequest {
            email,
            password: password.to_owned(),
        })?;
        self.persist(tokens)?;
        self.api.me()
    }

    pub fn sign_up(
        &self,
        email: &str,
        password: &str,
        display_name: Option<String>,
    ) -> Result<User, ApiError> {
        let email = normalize_email(email);
        let user = self.api.register(&RegisterRequest {
            email: email.clone(),
            password: password.to_owned(),
            display_name,
        })?;
        let tokens = self.api.login(&LoginRequest {
            email,
            password: password.to_owned(),
        })?;
        self.persist(tokens)?;
        Ok(user)
    }

    pub fn get_token(&self) -> Result<Option<String>, ApiError> {
        let _refresh_guard = self
            .refresh_gate
            .lock()
            .map_err(|_| ApiError::SecureStorage("refresh lock poisoned".into()))?;
        let mut current = self
            .cached
            .lock()
            .map_err(|_| ApiError::SecureStorage("session lock poisoned".into()))?;
        if current.is_none() {
            *current = self.secure_store.load()?;
        }
        let Some(session) = current.as_ref() else {
            return Ok(None);
        };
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
        let expires_at = compute_token_expiry(Utc::now(), refreshed.expires_in);
        let next = StoredSession {
            tokens: refreshed,
            expires_at,
        };
        self.secure_store.save(&next)?;
        self.api
            .set_access_token(Some(next.tokens.access_token.clone()));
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
        if let Ok(mut cached) = self.cached.lock() {
            *cached = None;
        }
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
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub category: Option<String>,
    pub q: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub sort: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ConceptFilters {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub domain: Option<String>,
    pub difficulty: Option<String>,
    pub q: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProductImage {
    pub id: String,
    pub url: String,
    pub alt: Option<String>,
    pub position: i32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub currency: String,
    pub stock: u32,
    pub status: String,
    pub category: Category,
    pub images: Vec<ProductImage>,
    #[serde(default)]
    pub fabric: Option<String>,
    #[serde(default)]
    pub care: Option<String>,
    #[serde(default)]
    pub length: Option<String>,
    #[serde(default)]
    pub blouse: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProductListResponse {
    pub items: Vec<Product>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Domain {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptSummary {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub difficulty: String,
    pub evidence_level: String,
    pub estimated_reading_minutes: u32,
    pub domain: Domain,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ContentSection {
    pub r#type: String,
    pub title: String,
    pub content: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub url: Option<String>,
    pub citation: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptSource {
    pub section_type: Option<String>,
    pub source: Source,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptRelation {
    pub relation_type: String,
    pub concept: ConceptSummary,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Concept {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub domain: Domain,
    pub difficulty: String,
    pub evidence_level: String,
    pub estimated_reading_minutes: u32,
    pub status: String,
    pub sections: Vec<ContentSection>,
    pub tags: Vec<String>,
    pub sources: Vec<ConceptSource>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConceptListResponse {
    pub items: Vec<ConceptSummary>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProductSize {
    Xs,
    S,
    M,
    L,
    Xl,
    Xxl,
}

#[derive(Clone, Debug, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub display_name: Option<String>,
    pub roles: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoredSession {
    pub tokens: TokenPair,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShippingProfile {
    pub phone_number: String,
    pub address_line_1: String,
    pub address_line_2: Option<String>,
    pub city: String,
    pub state_or_region: String,
    pub postal_code: String,
    pub country: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PaymentMethod {
    Prepaid,
    Cod,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrderItemRequest {
    pub product_id: String,
    pub quantity: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<ProductSize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrderCreateRequest {
    pub items: Vec<OrderItemRequest>,
    pub customer_email: String,
    pub recipient_name: String,
    pub phone_number: String,
    pub address_line_1: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line_2: Option<String>,
    pub city: String,
    pub state_or_region: String,
    pub postal_code: String,
    pub country: String,
    pub payment_method: PaymentMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OrderItemOut {
    pub product_name: String,
    #[serde(default)]
    pub size: Option<ProductSize>,
    pub quantity: u32,
    pub unit_price_inr: Decimal,
    pub line_total_inr: Decimal,
    #[serde(default)]
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OrderOut {
    pub id: String,
    pub order_number: String,
    pub payment_method: String,
    pub payment_status: String,
    pub order_status: String,
    #[serde(default)]
    pub promo_code: Option<String>,
    pub subtotal_inr: Decimal,
    pub discount_inr: Decimal,
    pub shipping_fee_inr: Decimal,
    pub cod_fee_inr: Decimal,
    pub total_inr: Decimal,
    pub currency: String,
    #[serde(default)]
    pub estimated_delivery_window: Option<String>,
    #[serde(default)]
    pub failure_reason: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub items: Vec<OrderItemOut>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OrderCreateResponse {
    pub order: OrderOut,
    #[serde(default)]
    pub razorpay: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PromoValidateRequest {
    pub code: String,
    pub subtotal_inr: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<PaymentMethod>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PromoValidateResponse {
    pub valid: bool,
    #[serde(default)]
    pub code: Option<String>,
    pub discount_inr: Decimal,
    pub shipping_fee_inr: Decimal,
    pub cod_fee_inr: Decimal,
    pub total_inr: Decimal,
    #[serde(default)]
    pub message: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ServiceabilityResponse {
    pub pincode: String,
    pub serviceable: bool,
    pub cod_available: bool,
    #[serde(default)]
    pub estimated_days_min: Option<u32>,
    #[serde(default)]
    pub estimated_days_max: Option<u32>,
    #[serde(default)]
    pub free_shipping_threshold_inr: Option<Decimal>,
    #[serde(default)]
    pub standard_shipping_fee_inr: Option<Decimal>,
    #[serde(default)]
    pub cod_fee_inr: Option<Decimal>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NotifyMeRequest {
    pub email: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MessageResponse {
    #[serde(default)]
    pub message: String,
}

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
        Self::entry()?
            .set_password(&raw)
            .map_err(|error| ApiError::SecureStorage(error.to_string()))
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
        Err(ApiError::SecureStorage(
            "Android Keystore is unavailable on this host".into(),
        ))
    }

    #[cfg(not(target_os = "android"))]
    pub fn load(&self) -> Result<Option<StoredSession>, ApiError> {
        Ok(None)
    }

    #[cfg(not(target_os = "android"))]
    pub fn clear(&self) -> Result<(), ApiError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};

    fn accept_with_deadline(listener: &TcpListener) -> Option<TcpStream> {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match listener.accept() {
                Ok((stream, _)) => return Some(stream),
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => return None,
            }
        }
    }

    fn respond(mut stream: TcpStream, status: &str, body: &str) {
        let mut request = [0; 2048];
        let _ = stream.read(&mut request);
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).unwrap();
        // Finish the response with a TCP half-close and let the client close
        // its side before dropping the socket. A direct drop can produce a
        // Windows connection reset before reqwest gets to retry the 503.
        stream.shutdown(Shutdown::Write).unwrap();
        let mut close = [0; 1];
        let _ = stream.read(&mut close);
    }

    #[test]
    fn base_url_uses_server_default_and_removes_trailing_slash() {
        let default = ApiClient::new(None).unwrap();
        assert_eq!(&*default.base_url, DEFAULT_BASE_URL);
        let custom = ApiClient::new(Some("https://example.test/api/v1/")).unwrap();
        assert_eq!(&*custom.base_url, "https://example.test/api/v1");
    }

    #[test]
    fn base_url_rejects_remote_http_and_embedded_credentials() {
        assert!(matches!(
            ApiClient::new(Some("http://example.test/api/v1")),
            Err(ApiError::InvalidBaseUrl)
        ));
        assert!(matches!(
            ApiClient::new(Some("https://user:password@example.test/api/v1")),
            Err(ApiError::InvalidBaseUrl)
        ));
        assert!(matches!(
            ApiClient::new(Some("https://example.test/api/v1?token=secret")),
            Err(ApiError::InvalidBaseUrl)
        ));
        assert!(ApiClient::new(Some("http://127.0.0.1:8000/api/v1")).is_ok());
    }

    #[test]
    fn api_response_reader_stops_at_the_configured_limit() {
        let payload = vec![b'x'; 10];
        let (bytes, exceeded) = read_bounded(std::io::Cursor::new(payload), 4).unwrap();
        assert!(exceeded);
        assert_eq!(bytes, b"xxxx");
    }

    #[test]
    fn api_error_detail_is_bounded_and_does_not_expose_non_json_bodies() {
        let long_detail = "x".repeat(MAX_ERROR_DETAIL_CHARS + 100);
        let json = serde_json::to_vec(&serde_json::json!({"detail": long_detail})).unwrap();
        assert_eq!(error_detail(&json).chars().count(), MAX_ERROR_DETAIL_CHARS);
        assert_eq!(
            error_detail(b"<html>internal server error</html>"),
            "The server returned an error response."
        );
    }

    #[test]
    fn idempotent_get_retries_one_server_error_within_the_budget() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let Some(first) = accept_with_deadline(&listener) else {
                return 0;
            };
            respond(first, "503 Service Unavailable", "{}");
            let Some(second) = accept_with_deadline(&listener) else {
                return 1;
            };
            respond(second, "200 OK", r#"{"ok":true}"#);
            2
        });
        let client = ApiClient::new(Some(&format!("http://{address}"))).unwrap();

        let result: Result<serde_json::Value, ApiError> = client.get("/retry-test", false);
        let served = server.join().unwrap();

        assert_eq!(served, 2, "GET retry result: {result:?}");
        assert_eq!(result.unwrap()["ok"], true);
    }

    #[test]
    fn product_list_decodes_a_live_catalogue_response_without_variants() {
        let response: ProductListResponse =
            serde_json::from_str(include_str!("fixtures/products-page-1.json")).unwrap();

        assert_eq!(response.page, 1);
        assert_eq!(response.page_size, 1);
        assert!(response.total >= 1);
        let product = response.items.first().unwrap();
        assert_eq!(product.name, "Scarlet Coral Embroidered Tiered Mini Dress");
        assert_eq!(product.currency, "INR");
        assert_eq!(product.price.to_string(), "779.00");
        assert_eq!(product.category.slug, "dress");
        assert_eq!(product.images.len(), 4);
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/products-page-1.json")).unwrap();
        assert!(raw["items"][0].get("variants").is_none());
    }

    #[test]
    fn public_catalogue_and_reality_responses_decode_live_samples() {
        let categories: Vec<Category> =
            serde_json::from_str(include_str!("fixtures/categories.json")).unwrap();
        let topics: Vec<Domain> =
            serde_json::from_str(include_str!("fixtures/topics.json")).unwrap();
        let concepts: ConceptListResponse =
            serde_json::from_str(include_str!("fixtures/concepts-page-1.json")).unwrap();
        let concept: Concept =
            serde_json::from_str(include_str!("fixtures/concept-detail.json")).unwrap();
        let related: Vec<ConceptRelation> =
            serde_json::from_str(include_str!("fixtures/concept-related.json")).unwrap();

        assert_eq!(categories.len(), 7);
        assert_eq!(topics.len(), 11);
        assert_eq!(concepts.total, 144);
        assert_eq!(concepts.items.len(), 1);
        assert_eq!(concept.slug, "adhd");
        assert_eq!(related.len(), 2);
    }

    #[test]
    fn authentication_and_profile_responses_match_openapi_shapes() {
        let tokens: TokenPair = serde_json::from_str(
            r#"{"access_token":"access","refresh_token":"refresh","expires_in":900,"token_type":"bearer"}"#,
        )
        .unwrap();
        let user: User = serde_json::from_str(
            r#"{"id":"9f2f4b8e-6f79-4eb7-88f3-3cc22ca8e2d1","email":"reader@example.com","display_name":null,"roles":["customer"]}"#,
        )
        .unwrap();
        let profile: ShippingProfile = serde_json::from_str(
            r#"{"phone_number":"+911234567890","address_line_1":"12 Sample Road","address_line_2":null,"city":"Mumbai","state_or_region":"Maharashtra","postal_code":"400001","country":"India"}"#,
        )
        .unwrap();

        assert_eq!(tokens.token_type, "bearer");
        assert_eq!(user.email, "reader@example.com");
        assert_eq!(profile.country, "India");
    }

    #[test]
    fn user_payload_matches_auth_schema() {
        let request = RegisterRequest {
            email: "a@example.com".into(),
            password: "a-long-password".into(),
            display_name: None,
        };
        let json = serde_json::to_value(request).unwrap();
        assert_eq!(json["email"], "a@example.com");
        assert!(json.get("display_name").is_none());
    }

    #[test]
    fn email_normalization_matches_web_client() {
        assert_eq!(
            normalize_email("  Person@Example.COM "),
            "person@example.com"
        );
    }

    #[test]
    fn slug_validation_rejects_traversal_and_delimiters() {
        assert!(validate_slug("scarlet-mini-dress").is_ok());
        assert!(validate_slug("adhd_v2.1").is_ok());
        assert!(validate_slug("Scarlet Coral Embroidered Tiered Mini Dress").is_ok());
        assert!(validate_slug("Silk & Linen Dress (Ruby)").is_ok());
        let err = validate_slug("a/b").unwrap_err();
        assert!(err.to_string().contains("invalid"));
        for bad in [
            "", "   ", ".", "..", "a..b", "../admin", "a/b", "a\\b", "a?b=1", "a#frag", "a%2fb",
            "a\nb",
        ] {
            assert!(validate_slug(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn segment_url_percent_encodes_spaces_in_product_slugs() {
        let client = ApiClient::new(Some("https://api.test/v1/")).unwrap();
        let url = client
            .segment_url(&["products", "Scarlet Coral Mini Dress"])
            .unwrap();
        assert_eq!(
            url.as_str(),
            "https://api.test/v1/products/Scarlet%20Coral%20Mini%20Dress"
        );
    }

    #[test]
    fn malformed_and_missing_field_product_json_return_errors() {
        for bad in [
            "",
            "{",
            r#"{"items":[{"id":"p1""#,
            r#"{"items":[{}],"total":1,"page":1,"page_size":16}"#,
            r#"{"items":"not-an-array","total":0,"page":1,"page_size":16}"#,
            r#"{"total":0,"page":1,"page_size":16}"#,
        ] {
            assert!(
                serde_json::from_str::<ProductListResponse>(bad).is_err(),
                "expected decode error for {bad:?}"
            );
        }
    }

    #[test]
    fn product_list_handles_huge_prices_zero_stock_unicode_and_500_items() {
        let items: Vec<serde_json::Value> = (0..500)
            .map(|idx| {
                let price = if idx == 0 {
                    "9999999999999999999999999.99"
                } else {
                    "1299.50"
                };
                let stock = if idx % 5 == 0 { 0 } else { 3 };
                serde_json::json!({
                    "id": format!("p-{idx}"),
                    "name": format!("Kāiyō Silk Dress №{idx} ✨"),
                    "slug": format!("kaiyo-dress-{idx}"),
                    "description": null,
                    "price": price,
                    "currency": "INR",
                    "stock": stock,
                    "status": "published",
                    "category": {
                        "id": "cat-1",
                        "name": "Dresses",
                        "slug": "dresses"
                    },
                    "images": []
                })
            })
            .collect();
        let payload = serde_json::json!({
            "items": items,
            "total": 500,
            "page": 1,
            "page_size": 500
        });
        let raw = serde_json::to_string(&payload).unwrap();
        let parsed: ProductListResponse = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed.items.len(), 500);
        assert_eq!(parsed.total, 500);
        assert_eq!(parsed.items[0].stock, 0);
        assert!(parsed.items[0].name.contains("Kāiyō"));
        assert_eq!(
            parsed.items[0].price.to_string(),
            "9999999999999999999999999.99"
        );
    }

    #[test]
    fn order_create_request_omits_optional_empty_fields_and_uses_cod() {
        let req = OrderCreateRequest {
            items: vec![OrderItemRequest {
                product_id: "prod-1".into(),
                quantity: 2,
                size: Some(ProductSize::M),
            }],
            customer_email: "buyer@example.com".into(),
            recipient_name: "Asha Rao".into(),
            phone_number: "9876543210".into(),
            address_line_1: "12 MG Road".into(),
            address_line_2: None,
            city: "Bengaluru".into(),
            state_or_region: "Karnataka".into(),
            postal_code: "560001".into(),
            country: "India".into(),
            payment_method: PaymentMethod::Cod,
            promo_code: None,
            idempotency_key: Some("fsoc-test-key-0001".into()),
        };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["payment_method"], "cod");
        assert_eq!(json["idempotency_key"], "fsoc-test-key-0001");
        assert_eq!(json["items"][0]["size"], "M");
        assert!(json.get("promo_code").is_none());
        assert!(json.get("address_line_2").is_none());
    }

    #[test]
    fn order_promo_serviceability_and_product_details_parse_decimal_strings() {
        let order_resp: OrderCreateResponse = serde_json::from_str(
            r#"{
                "order": {
                    "id": "ord-1",
                    "order_number": "FS-2026-0001",
                    "payment_method": "cod",
                    "payment_status": "pending",
                    "order_status": "confirmed",
                    "promo_code": "WELCOME",
                    "subtotal_inr": "1558.00",
                    "discount_inr": "155.80",
                    "shipping_fee_inr": "0.00",
                    "cod_fee_inr": "49.00",
                    "total_inr": "1451.20",
                    "currency": "INR",
                    "estimated_delivery_window": "4-6 business days",
                    "failure_reason": null,
                    "created_at": "2026-12-31T00:00:00Z",
                    "items": [{
                        "product_name": "Coral Dress",
                        "size": "S",
                        "quantity": 2,
                        "unit_price_inr": "779.00",
                        "line_total_inr": "1558.00",
                        "image_url": null
                    }]
                },
                "razorpay": null
            }"#,
        )
        .unwrap();
        assert_eq!(order_resp.order.order_number, "FS-2026-0001");
        assert_eq!(order_resp.order.subtotal_inr.to_string(), "1558.00");
        assert_eq!(order_resp.order.discount_inr.to_string(), "155.80");
        assert_eq!(order_resp.order.cod_fee_inr.to_string(), "49.00");
        assert_eq!(order_resp.order.total_inr.to_string(), "1451.20");
        assert_eq!(order_resp.order.items.len(), 1);

        let promo: PromoValidateResponse = serde_json::from_str(
            r#"{
                "valid": true,
                "code": "SAVE10",
                "discount_inr": "100.00",
                "shipping_fee_inr": "79.00",
                "cod_fee_inr": "49.00",
                "total_inr": "1028.00",
                "message": "Code applied."
            }"#,
        )
        .unwrap();
        assert!(promo.valid);
        assert_eq!(promo.total_inr.to_string(), "1028.00");

        let unserviceable: ServiceabilityResponse = serde_json::from_str(
            r#"{
                "pincode": "999999",
                "serviceable": false,
                "cod_available": false,
                "estimated_days_min": null,
                "estimated_days_max": null,
                "free_shipping_threshold_inr": null,
                "standard_shipping_fee_inr": null,
                "cod_fee_inr": null
            }"#,
        )
        .unwrap();
        assert!(!unserviceable.serviceable);
        assert!(!unserviceable.cod_available);

        let product: Product = serde_json::from_str(
            r#"{
                "id": "p1",
                "name": "Silk Saree",
                "slug": "silk-saree",
                "description": null,
                "price": "2499.00",
                "currency": "INR",
                "stock": 3,
                "status": "published",
                "category": {"id": "c1", "name": "Saree", "slug": "saree"},
                "images": [],
                "fabric": "Pure Mulberry Silk",
                "care": "Dry clean only",
                "length": "5.5m",
                "blouse": "0.8m unstitched"
            }"#,
        )
        .unwrap();
        assert_eq!(product.fabric.as_deref(), Some("Pure Mulberry Silk"));
        assert_eq!(product.blouse.as_deref(), Some("0.8m unstitched"));
    }

    #[test]
    fn pincode_and_order_number_validators_reject_invalid_inputs() {
        assert_eq!(validate_pincode("560001").unwrap(), "560001");
        assert_eq!(validate_pincode(" 400001 ").unwrap(), "400001");
        for bad in ["", "12345", "1234567", "56000a", "56 001", "../123"] {
            assert!(validate_pincode(bad).is_err(), "accepted {bad:?}");
        }

        assert_eq!(
            validate_order_number("FS-2026_0001").unwrap(),
            "FS-2026_0001"
        );
        for bad in ["", "   ", ".", "..", "FS/1", "FS?a=1", "FS..1", "a b"] {
            assert!(validate_order_number(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn compute_token_expiry_handles_extreme_expires_in_without_panic() {
        let now = Utc::now();
        assert_eq!(compute_token_expiry(now, 0), now);
        assert!(compute_token_expiry(now, 900) > now);
        let max_clamped = compute_token_expiry(now, u64::MAX);
        assert!(max_clamped > now);
        assert_eq!((max_clamped - now).num_seconds(), MAX_TOKEN_TTL_SECS as i64);
        let i64_max = compute_token_expiry(now, i64::MAX as u64);
        assert_eq!((i64_max - now).num_seconds(), MAX_TOKEN_TTL_SECS as i64);
    }

    #[test]
    fn malformed_order_promo_serviceability_and_concept_json_degrade_safely() {
        // Missing/wrong-type required fields must fail decode cleanly (no panic).
        for bad in [
            r#"{}"#,
            r#"{"valid":"yes","discount_inr":"0","shipping_fee_inr":"0","cod_fee_inr":"0","total_inr":"0"}"#,
            r#"{"valid":true,"discount_inr":null,"shipping_fee_inr":"0","cod_fee_inr":"0","total_inr":"0"}"#,
        ] {
            assert!(
                serde_json::from_str::<PromoValidateResponse>(bad).is_err(),
                "expected promo decode error for {bad:?}"
            );
        }

        for bad in [
            r#"{}"#,
            r#"{"pincode":560001,"serviceable":true,"cod_available":true}"#,
            r#"{"pincode":"560001","serviceable":"true","cod_available":true}"#,
        ] {
            assert!(
                serde_json::from_str::<ServiceabilityResponse>(bad).is_err(),
                "expected serviceability decode error for {bad:?}"
            );
        }

        // Valid shapes with empty arrays, unicode/emoji/RTL, extremely long strings,
        // duplicate IDs, invalid dates/URLs, zero/negative prices must decode without panic.
        let long_name = "أزياء ✨ ".repeat(200);
        let raw = serde_json::json!({
            "items": [
                {
                    "id": "dup-1",
                    "name": long_name,
                    "slug": "rtl-piece",
                    "description": null,
                    "price": "0.00",
                    "currency": "INR",
                    "stock": 0,
                    "status": "published",
                    "category": {"id": "c1", "name": "Dresses", "slug": "dress"},
                    "images": []
                },
                {
                    "id": "dup-1",
                    "name": "Negative Price Fixture",
                    "slug": "neg-price",
                    "description": "",
                    "price": "-10.00",
                    "currency": "INR",
                    "stock": u32::MAX,
                    "status": "published",
                    "category": {"id": "c1", "name": "Dresses", "slug": "dress"},
                    "images": [{"id": "img-1", "url": "not-a-valid-url", "alt": null, "position": -5}]
                }
            ],
            "total": 2,
            "page": 1,
            "page_size": 16
        })
        .to_string();
        let parsed: ProductListResponse = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(parsed.items[0].price, Decimal::ZERO);
        assert_eq!(parsed.items[1].price, Decimal::from(-10));
        assert_eq!(parsed.items[1].stock, u32::MAX);

        // Order with invalid date string and empty items still decodes.
        let order: OrderOut = serde_json::from_str(
            r#"{
                "id": "o1",
                "order_number": "FS-BAD-DATE",
                "payment_method": "cod",
                "payment_status": "pending",
                "order_status": "created",
                "subtotal_inr": "0.00",
                "discount_inr": "0.00",
                "shipping_fee_inr": "0.00",
                "cod_fee_inr": "0.00",
                "total_inr": "0.00",
                "currency": "INR",
                "created_at": "not-a-date",
                "items": []
            }"#,
        )
        .unwrap();
        assert_eq!(order.created_at.as_deref(), Some("not-a-date"));
        assert!(order.items.is_empty());

        // Empty concepts page decodes cleanly.
        let concepts: ConceptListResponse =
            serde_json::from_str(r#"{"items":[],"total":0,"page":1,"page_size":16}"#).unwrap();
        assert!(concepts.items.is_empty());
    }
}
