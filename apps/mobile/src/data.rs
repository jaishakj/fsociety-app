//! Single background I/O lane for typed backend operations. Callers submit
//! commands from the UI thread and drain results from the returned receiver.

use fsociety_api::{
    ApiClient, AuthSession, Category, Concept, ConceptFilters, ConceptListResponse,
    ConceptRelation, Domain, MessageResponse, OrderCreateRequest, OrderCreateResponse, OrderOut,
    Product, ProductFilters, ProductListResponse, PromoValidateRequest, PromoValidateResponse,
    RegisterRequest, ServiceabilityResponse, ShippingProfile, User,
};
use makepad_widgets::makepad_platform::thread::SignalToUI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

enum Request {
    Products(ProductFilters),
    Product(String),
    Categories,
    Topics,
    Concepts(ConceptFilters),
    Concept(String),
    Related(String),
    SignIn {
        seq: u64,
        email: String,
        password: String,
    },
    SignUp {
        seq: u64,
        input: RegisterRequest,
    },
    Account {
        seq: u64,
    },
    Profile {
        seq: u64,
    },
    SaveProfile {
        seq: u64,
        profile: ShippingProfile,
    },
    SignOut {
        seq: u64,
    },
    Serviceability(String),
    ValidatePromo {
        seq: u64,
        input: PromoValidateRequest,
    },
    CreateOrder(OrderCreateRequest),
    GetOrder {
        seq: u64,
        order_number: String,
        email: String,
    },
    NotifyMe {
        seq: u64,
        slug: String,
        email: String,
    },
    ForgotPassword {
        seq: u64,
        email: String,
    },
}

impl Request {
    fn policy(&self) -> Option<RequestPolicy> {
        let (cache_key, cancel_key, ttl) = match self {
            Self::Products(filters) => (
                CacheKey::Products(format!("{filters:?}")),
                CancelKey::Products(product_query_scope(filters)),
                Duration::from_secs(60),
            ),
            Self::Product(slug) => (
                CacheKey::Product(slug.clone()),
                CancelKey::Product(slug.clone()),
                Duration::from_secs(120),
            ),
            Self::Categories => (
                CacheKey::Categories,
                CancelKey::Categories,
                Duration::from_secs(10 * 60),
            ),
            Self::Topics => (
                CacheKey::Topics,
                CancelKey::Topics,
                Duration::from_secs(10 * 60),
            ),
            Self::Concepts(filters) => (
                CacheKey::Concepts(format!("{filters:?}")),
                CancelKey::Concepts,
                Duration::from_secs(60),
            ),
            Self::Concept(slug) => (
                CacheKey::Concept(slug.clone()),
                CancelKey::Concept(slug.clone()),
                Duration::from_secs(120),
            ),
            Self::Related(slug) => (
                CacheKey::Related(slug.clone()),
                CancelKey::Related(slug.clone()),
                Duration::from_secs(120),
            ),
            Self::Serviceability(pincode) => (
                CacheKey::Serviceability(pincode.clone()),
                CancelKey::Serviceability,
                Duration::from_secs(5 * 60),
            ),
            Self::SignIn { .. }
            | Self::SignUp { .. }
            | Self::Account { .. }
            | Self::Profile { .. }
            | Self::SaveProfile { .. }
            | Self::SignOut { .. }
            | Self::ValidatePromo { .. }
            | Self::CreateOrder(_)
            | Self::GetOrder { .. }
            | Self::NotifyMe { .. }
            | Self::ForgotPassword { .. } => return None,
        };
        Some(RequestPolicy {
            cache_key,
            cancel_key,
            ttl,
        })
    }
}

#[derive(Clone, Debug)]
pub enum DataEvent {
    Products {
        filters: ProductFilters,
        result: Result<ProductListResponse, String>,
    },
    Product {
        slug: String,
        result: Result<Product, String>,
    },
    Categories(Result<Vec<Category>, String>),
    Topics(Result<Vec<Domain>, String>),
    Concepts {
        filters: ConceptFilters,
        result: Result<ConceptListResponse, String>,
    },
    Concept {
        slug: String,
        result: Result<Concept, String>,
    },
    Related(Result<Vec<ConceptRelation>, String>),
    SignedIn {
        seq: u64,
        result: Result<User, String>,
    },
    SignedUp {
        seq: u64,
        result: Result<User, String>,
    },
    Account {
        seq: u64,
        result: Result<User, String>,
    },
    Profile {
        seq: u64,
        result: Result<ShippingProfile, String>,
    },
    ProfileSaved {
        seq: u64,
        result: Result<ShippingProfile, String>,
    },
    SignedOut {
        seq: u64,
        result: Result<(), String>,
    },
    Serviceability {
        pincode: String,
        result: Result<ServiceabilityResponse, String>,
    },
    PromoValidated {
        seq: u64,
        result: Result<PromoValidateResponse, String>,
    },
    OrderCreated(Result<OrderCreateResponse, String>),
    OrderLoaded {
        seq: u64,
        order_number: String,
        result: Result<OrderOut, String>,
    },
    NotifyMeSubmitted {
        seq: u64,
        slug: String,
        result: Result<MessageResponse, String>,
    },
    ForgotPasswordSubmitted {
        seq: u64,
        result: Result<MessageResponse, String>,
    },
    WorkerError(String),
}

impl DataEvent {
    fn is_cacheable(&self) -> bool {
        match self {
            Self::Products { result, .. } => result.is_ok(),
            Self::Product { result, .. } => result.is_ok(),
            Self::Categories(result) => result.is_ok(),
            Self::Topics(result) => result.is_ok(),
            Self::Concepts { result, .. } => result.is_ok(),
            Self::Concept { result, .. } => result.is_ok(),
            Self::Related(result) => result.is_ok(),
            Self::Serviceability { result, .. } => result.is_ok(),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum CacheKey {
    Products(String),
    Product(String),
    Categories,
    Topics,
    Concepts(String),
    Concept(String),
    Related(String),
    Serviceability(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum CancelKey {
    Products(String),
    Product(String),
    Categories,
    Topics,
    Concepts,
    Concept(String),
    Related(String),
    Serviceability,
}

fn product_query_scope(filters: &ProductFilters) -> String {
    format!(
        "{:?}",
        (
            filters.page_size,
            filters.category.as_deref(),
            filters.q.as_deref(),
            filters.min_price,
            filters.max_price,
            filters.sort.as_deref(),
        )
    )
}

#[derive(Clone, Debug)]
struct RequestPolicy {
    cache_key: CacheKey,
    cancel_key: CancelKey,
    ttl: Duration,
}

struct CachedEvent {
    event: DataEvent,
    expires_at: Instant,
    last_accessed: Instant,
}

#[derive(Default)]
struct RequestState {
    generations: std::collections::HashMap<CancelKey, u64>,
    in_flight: std::collections::HashMap<CacheKey, u64>,
    cache: std::collections::HashMap<CacheKey, CachedEvent>,
}

struct RequestTask {
    request: Request,
    policy: Option<RequestPolicy>,
    generation: Option<u64>,
}

pub struct DataWorker {
    workers: Vec<mpsc::Sender<RequestTask>>,
    next_worker: AtomicUsize,
    state: Arc<Mutex<RequestState>>,
    event_sender: mpsc::Sender<DataEvent>,
    pub events: mpsc::Receiver<DataEvent>,
}

impl DataWorker {
    pub fn new() -> Self {
        let (event_tx, event_rx) = mpsc::channel();
        let api = Arc::new(OnceLock::new());
        let auth = Arc::new(Mutex::new(None));
        let state = Arc::new(Mutex::new(RequestState::default()));
        let mut workers = Vec::with_capacity(3);
        for worker_index in 0..3 {
            let (request_tx, request_rx) = mpsc::channel();
            let events = event_tx.clone();
            let api = Arc::clone(&api);
            let auth = Arc::clone(&auth);
            let state = Arc::clone(&state);
            if std::thread::Builder::new()
                .name(format!("fsociety-api-{worker_index}"))
                .spawn(move || run(request_rx, events, api, auth, state))
                .is_ok()
            {
                workers.push(request_tx);
            }
        }
        Self {
            workers,
            next_worker: AtomicUsize::new(0),
            state,
            event_sender: event_tx,
            events: event_rx,
        }
    }

    /// Returns true if no API worker thread could be spawned (low-memory pressure).
    pub fn is_degraded(&self) -> bool {
        self.workers.is_empty()
    }

    fn submit(&self, request: Request) -> Result<(), String> {
        let policy = request.policy();
        let generation = if let Some(policy) = policy.as_ref() {
            let now = Instant::now();
            let (cached, is_fresh, duplicate, generation) = {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "API request state is unavailable".to_owned())?;
                let current_generation = state
                    .generations
                    .get(&policy.cancel_key)
                    .copied()
                    .unwrap_or_default();
                let cached = state.cache.get_mut(&policy.cache_key).map(|cached| {
                    cached.last_accessed = now;
                    (cached.event.clone(), cached.expires_at > now)
                });
                let duplicate = state.in_flight.get(&policy.cache_key) == Some(&current_generation);
                let is_fresh = cached.as_ref().is_some_and(|(_, fresh)| *fresh);
                if is_fresh {
                    let generation = state
                        .generations
                        .entry(policy.cancel_key.clone())
                        .or_default();
                    *generation = generation.wrapping_add(1).max(1);
                    (cached.map(|(event, _)| event), true, false, None)
                } else if duplicate {
                    (cached.map(|(event, _)| event), false, true, None)
                } else {
                    let generation = state
                        .generations
                        .entry(policy.cancel_key.clone())
                        .or_default();
                    *generation = generation.wrapping_add(1).max(1);
                    let generation = *generation;
                    state.in_flight.insert(policy.cache_key.clone(), generation);
                    (
                        cached.map(|(event, _)| event),
                        false,
                        false,
                        Some(generation),
                    )
                }
            };
            if let Some(event) = cached {
                self.send_cached(event)?;
            }
            if is_fresh || duplicate {
                return Ok(());
            }
            generation
        } else {
            None
        };

        let task = RequestTask {
            request,
            policy: policy.clone(),
            generation,
        };
        if self.workers.is_empty() {
            if let (Some(policy), Some(generation)) = (policy, generation) {
                if let Ok(mut state) = self.state.lock() {
                    if state.in_flight.get(&policy.cache_key) == Some(&generation) {
                        state.in_flight.remove(&policy.cache_key);
                    }
                }
            }
            return Err("API worker is unavailable".to_owned());
        }
        let index = self.next_worker.fetch_add(1, Ordering::Relaxed) % self.workers.len();
        let sent = self
            .workers
            .get(index)
            .is_some_and(|worker| worker.send(task).is_ok());
        if !sent {
            if let (Some(policy), Some(generation)) = (policy, generation) {
                if let Ok(mut state) = self.state.lock() {
                    if state.in_flight.get(&policy.cache_key) == Some(&generation) {
                        state.in_flight.remove(&policy.cache_key);
                    }
                }
            }
            return Err("API worker is unavailable".to_owned());
        }
        Ok(())
    }

    fn send_cached(&self, event: DataEvent) -> Result<(), String> {
        self.event_sender
            .send(event)
            .map_err(|_| "API worker is unavailable".to_owned())?;
        SignalToUI::set_ui_signal();
        Ok(())
    }

    pub fn products(&self, filters: ProductFilters) -> Result<(), String> {
        self.submit(Request::Products(filters))
    }
    pub fn product(&self, slug: impl Into<String>) -> Result<(), String> {
        self.submit(Request::Product(slug.into()))
    }
    pub fn categories(&self) -> Result<(), String> {
        self.submit(Request::Categories)
    }
    pub fn topics(&self) -> Result<(), String> {
        self.submit(Request::Topics)
    }
    pub fn concepts(&self, filters: ConceptFilters) -> Result<(), String> {
        self.submit(Request::Concepts(filters))
    }
    pub fn concept(&self, slug: impl Into<String>) -> Result<(), String> {
        self.submit(Request::Concept(slug.into()))
    }
    pub fn related(&self, slug: impl Into<String>) -> Result<(), String> {
        self.submit(Request::Related(slug.into()))
    }
    pub fn sign_in(&self, seq: u64, email: String, password: String) -> Result<(), String> {
        self.submit(Request::SignIn {
            seq,
            email,
            password,
        })
    }
    pub fn sign_up(&self, seq: u64, input: RegisterRequest) -> Result<(), String> {
        self.submit(Request::SignUp { seq, input })
    }
    pub fn account(&self, seq: u64) -> Result<(), String> {
        self.submit(Request::Account { seq })
    }
    pub fn profile(&self, seq: u64) -> Result<(), String> {
        self.submit(Request::Profile { seq })
    }
    pub fn save_profile(&self, seq: u64, profile: ShippingProfile) -> Result<(), String> {
        self.submit(Request::SaveProfile { seq, profile })
    }
    pub fn sign_out(&self, seq: u64) -> Result<(), String> {
        self.submit(Request::SignOut { seq })
    }
    pub fn serviceability(&self, pincode: impl Into<String>) -> Result<(), String> {
        self.submit(Request::Serviceability(pincode.into()))
    }
    pub fn validate_promo(&self, seq: u64, input: PromoValidateRequest) -> Result<(), String> {
        self.submit(Request::ValidatePromo { seq, input })
    }
    pub fn create_order(&self, input: OrderCreateRequest) -> Result<(), String> {
        self.submit(Request::CreateOrder(input))
    }
    pub fn get_order(&self, seq: u64, order_number: String, email: String) -> Result<(), String> {
        self.submit(Request::GetOrder {
            seq,
            order_number,
            email,
        })
    }
    pub fn notify_me(&self, seq: u64, slug: String, email: String) -> Result<(), String> {
        self.submit(Request::NotifyMe { seq, slug, email })
    }
    pub fn forgot_password(&self, seq: u64, email: String) -> Result<(), String> {
        self.submit(Request::ForgotPassword { seq, email })
    }
}

impl Default for DataWorker {
    fn default() -> Self {
        Self::new()
    }
}

fn run(
    requests: mpsc::Receiver<RequestTask>,
    events: mpsc::Sender<DataEvent>,
    api: Arc<OnceLock<Result<ApiClient, String>>>,
    auth: Arc<Mutex<Option<AuthSession>>>,
    state: Arc<Mutex<RequestState>>,
) {
    while let Ok(task) = requests.recv() {
        if !task_is_current(&state, task.policy.as_ref(), task.generation) {
            continue;
        }
        let RequestTask {
            request,
            policy,
            generation,
        } = task;
        let event = match api.get_or_init(create_api_client) {
            Ok(api) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                process_request(request, api, &auth)
            }))
            .unwrap_or_else(|payload| {
                DataEvent::WorkerError(format!(
                    "API request panicked; the worker recovered: {}",
                    panic_message(payload.as_ref())
                ))
            }),
            Err(message) => failed_request(request, message.clone()),
        };
        if !finish_request(&events, &state, policy.as_ref(), generation, event) {
            return;
        }
    }
}

fn task_is_current(
    state: &Mutex<RequestState>,
    policy: Option<&RequestPolicy>,
    generation: Option<u64>,
) -> bool {
    let (Some(policy), Some(generation)) = (policy, generation) else {
        return true;
    };
    let Ok(mut state) = state.lock() else {
        return false;
    };
    let current = state.generations.get(&policy.cancel_key) == Some(&generation)
        && state.in_flight.get(&policy.cache_key) == Some(&generation);
    if !current && state.in_flight.get(&policy.cache_key) == Some(&generation) {
        state.in_flight.remove(&policy.cache_key);
    }
    current
}

fn finish_request(
    events: &mpsc::Sender<DataEvent>,
    state: &Mutex<RequestState>,
    policy: Option<&RequestPolicy>,
    generation: Option<u64>,
    event: DataEvent,
) -> bool {
    if let (Some(policy), Some(generation)) = (policy, generation) {
        let Ok(mut state) = state.lock() else {
            return true;
        };
        let current = state.generations.get(&policy.cancel_key) == Some(&generation)
            && state.in_flight.get(&policy.cache_key) == Some(&generation);
        if state.in_flight.get(&policy.cache_key) == Some(&generation) {
            state.in_flight.remove(&policy.cache_key);
        }
        if !current {
            return true;
        }
        if event.is_cacheable() {
            if state.cache.len() >= 32 && !state.cache.contains_key(&policy.cache_key) {
                if let Some(oldest) = state
                    .cache
                    .iter()
                    .min_by_key(|(_, cached)| cached.last_accessed)
                    .map(|(key, _)| key.clone())
                {
                    state.cache.remove(&oldest);
                }
            }
            let now = Instant::now();
            state.cache.insert(
                policy.cache_key.clone(),
                CachedEvent {
                    event: event.clone(),
                    expires_at: now + policy.ttl,
                    last_accessed: now,
                },
            );
        }
    }
    send_event(events, event)
}

fn create_api_client() -> Result<ApiClient, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ApiClient::new(None)))
        .map_err(|payload| {
            format!(
                "API client initialization panicked: {}",
                panic_message(payload.as_ref())
            )
        })?
        .map_err(|error| format!("API client initialization failed: {error}"))
}

fn process_request(
    request: Request,
    api: &ApiClient,
    auth: &Mutex<Option<AuthSession>>,
) -> DataEvent {
    match request {
        Request::Products(filters) => DataEvent::Products {
            result: api.products(&filters).map_err(err),
            filters,
        },
        Request::Product(slug) => DataEvent::Product {
            result: api.product(&slug).map_err(err),
            slug,
        },
        Request::Categories => DataEvent::Categories(api.categories().map_err(err)),
        Request::Topics => DataEvent::Topics(api.topics().map_err(err)),
        Request::Concepts(filters) => DataEvent::Concepts {
            result: api.concepts(&filters).map_err(err),
            filters,
        },
        Request::Concept(slug) => DataEvent::Concept {
            result: api.concept(&slug).map_err(err),
            slug,
        },
        Request::Related(slug) => DataEvent::Related(api.related_concepts(&slug).map_err(err)),
        Request::SignIn {
            seq,
            email,
            password,
        } => DataEvent::SignedIn {
            seq,
            result: auth_request(auth, api, |session| {
                session.sign_in(&email, &password).map_err(err)
            }),
        },
        Request::SignUp { seq, input } => DataEvent::SignedUp {
            seq,
            result: auth_request(auth, api, |session| {
                session
                    .sign_up(&input.email, &input.password, input.display_name)
                    .map_err(err)
            }),
        },
        Request::Account { seq } => DataEvent::Account {
            seq,
            result: auth_request(auth, api, |session| {
                session
                    .get_token()
                    .map_err(err)?
                    .ok_or_else(|| "Please sign in to continue.".to_owned())?;
                api.me().map_err(err)
            }),
        },
        Request::Profile { seq } => DataEvent::Profile {
            seq,
            result: auth_request(auth, api, |session| {
                session
                    .get_token()
                    .map_err(err)?
                    .ok_or_else(|| "Please sign in to continue.".to_owned())?;
                api.shipping_profile().map_err(err)
            }),
        },
        Request::SaveProfile { seq, profile } => DataEvent::ProfileSaved {
            seq,
            result: auth_request(auth, api, |session| {
                session
                    .get_token()
                    .map_err(err)?
                    .ok_or_else(|| "Please sign in to continue.".to_owned())?;
                api.save_shipping_profile(&profile).map_err(err)
            }),
        },
        Request::SignOut { seq } => DataEvent::SignedOut {
            seq,
            result: auth_request(auth, api, |session| session.sign_out().map_err(err)),
        },
        Request::Serviceability(pincode) => DataEvent::Serviceability {
            result: api.serviceability(&pincode).map_err(err),
            pincode,
        },
        Request::ValidatePromo { seq, input } => DataEvent::PromoValidated {
            seq,
            result: api.validate_promo(&input).map_err(err),
        },
        Request::CreateOrder(input) => {
            DataEvent::OrderCreated(auth_request(auth, api, |session| {
                session
                    .get_token()
                    .map_err(err)?
                    .ok_or_else(|| "Please sign in to place an order.".to_owned())?;
                api.create_order(&input).map_err(err)
            }))
        }
        Request::GetOrder {
            seq,
            order_number,
            email,
        } => DataEvent::OrderLoaded {
            seq,
            result: auth_request(auth, api, |session| {
                session
                    .get_token()
                    .map_err(err)?
                    .ok_or_else(|| "Please sign in to track an order.".to_owned())?;
                api.get_order(&order_number, &email).map_err(err)
            }),
            order_number,
        },
        Request::NotifyMe { seq, slug, email } => DataEvent::NotifyMeSubmitted {
            seq,
            result: api.notify_me(&slug, &email).map_err(err),
            slug,
        },
        Request::ForgotPassword { seq, email } => DataEvent::ForgotPasswordSubmitted {
            seq,
            result: api.forgot_password(&email).map_err(err),
        },
    }
}

fn auth_request<T>(
    auth: &Mutex<Option<AuthSession>>,
    api: &ApiClient,
    operation: impl FnOnce(&AuthSession) -> Result<T, String>,
) -> Result<T, String> {
    let mut auth = auth
        .lock()
        .map_err(|_| "Secure sign-in storage is unavailable.".to_owned())?;
    operation(auth_session(&mut auth, api)?)
}

fn send_event(events: &mpsc::Sender<DataEvent>, event: DataEvent) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    SignalToUI::set_ui_signal();
    true
}

fn err(error: impl ToString) -> String {
    error.to_string()
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("unknown panic")
}

fn auth_session<'a>(
    auth: &'a mut Option<AuthSession>,
    api: &ApiClient,
) -> Result<&'a AuthSession, String> {
    if auth.is_none() {
        let initialized = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            AuthSession::new(api.clone())
        }))
        .map_err(|_| "Secure sign-in storage failed during initialization.".to_owned())?
        .map_err(err)?;
        *auth = Some(initialized);
    }
    auth.as_ref()
        .ok_or_else(|| "Secure sign-in storage could not be initialized.".to_owned())
}

fn failed_request(request: Request, message: String) -> DataEvent {
    match request {
        Request::Products(filters) => DataEvent::Products {
            filters,
            result: Err(message),
        },
        Request::Product(slug) => DataEvent::Product {
            slug,
            result: Err(message),
        },
        Request::Categories => DataEvent::Categories(Err(message)),
        Request::Topics => DataEvent::Topics(Err(message)),
        Request::Concepts(filters) => DataEvent::Concepts {
            filters,
            result: Err(message),
        },
        Request::Concept(slug) => DataEvent::Concept {
            slug,
            result: Err(message),
        },
        Request::Related(_) => DataEvent::Related(Err(message)),
        Request::SignIn { seq, .. } => DataEvent::SignedIn {
            seq,
            result: Err(message),
        },
        Request::SignUp { seq, .. } => DataEvent::SignedUp {
            seq,
            result: Err(message),
        },
        Request::Account { seq } => DataEvent::Account {
            seq,
            result: Err(message),
        },
        Request::Profile { seq } => DataEvent::Profile {
            seq,
            result: Err(message),
        },
        Request::SaveProfile { seq, .. } => DataEvent::ProfileSaved {
            seq,
            result: Err(message),
        },
        Request::SignOut { seq } => DataEvent::SignedOut {
            seq,
            result: Err(message),
        },
        Request::Serviceability(pincode) => DataEvent::Serviceability {
            pincode,
            result: Err(message),
        },
        Request::ValidatePromo { seq, .. } => DataEvent::PromoValidated {
            seq,
            result: Err(message),
        },
        Request::CreateOrder(_) => DataEvent::OrderCreated(Err(message)),
        Request::GetOrder {
            seq, order_number, ..
        } => DataEvent::OrderLoaded {
            seq,
            order_number,
            result: Err(message),
        },
        Request::NotifyMe { seq, slug, .. } => DataEvent::NotifyMeSubmitted {
            seq,
            slug,
            result: Err(message),
        },
        Request::ForgotPassword { seq, .. } => DataEvent::ForgotPasswordSubmitted {
            seq,
            result: Err(message),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{
        finish_request, task_is_current, CacheKey, CancelKey, DataEvent, Request, RequestState,
    };
    use fsociety_api::ProductFilters;
    use std::collections::HashMap;
    use std::sync::{mpsc, Mutex};
    use std::time::Duration;

    #[test]
    fn request_policies_use_the_expected_cache_lifetimes() {
        assert_eq!(
            Request::Products(ProductFilters::default())
                .policy()
                .unwrap()
                .ttl,
            Duration::from_secs(60)
        );
        assert_eq!(
            Request::Product("shirt".to_owned()).policy().unwrap().ttl,
            Duration::from_secs(120)
        );
        assert_eq!(
            Request::Categories.policy().unwrap().ttl,
            Duration::from_secs(600)
        );
        assert_eq!(
            Request::Topics.policy().unwrap().ttl,
            Duration::from_secs(600)
        );
        assert!(Request::Account { seq: 1 }.policy().is_none());
    }

    #[test]
    fn product_pages_share_a_cancellation_group_but_categories_do_not() {
        let first = Request::Products(ProductFilters::default())
            .policy()
            .unwrap();
        let second = Request::Products(ProductFilters {
            page: Some(2),
            ..ProductFilters::default()
        })
        .policy()
        .unwrap();

        assert_ne!(first.cache_key, second.cache_key);
        assert_eq!(first.cancel_key, second.cancel_key);
        let dress = Request::Products(ProductFilters {
            category: Some("dress".to_owned()),
            ..ProductFilters::default()
        })
        .policy()
        .unwrap();
        assert_ne!(first.cancel_key, dress.cancel_key);
    }

    #[test]
    fn queued_superseded_request_is_discarded_and_releases_its_flight_slot() {
        let policy = Request::Products(ProductFilters::default())
            .policy()
            .unwrap();
        let mut state = RequestState::default();
        state.generations.insert(policy.cancel_key.clone(), 2);
        state.in_flight.insert(policy.cache_key.clone(), 1);
        let state = Mutex::new(state);

        assert!(!task_is_current(&state, Some(&policy), Some(1)));
        assert!(state.lock().unwrap().in_flight.is_empty());
    }

    #[test]
    fn latest_successful_response_is_sent_and_cached() {
        let policy = Request::Categories.policy().unwrap();
        let mut state = RequestState {
            generations: HashMap::from([(CancelKey::Categories, 1)]),
            in_flight: HashMap::from([(CacheKey::Categories, 1)]),
            ..RequestState::default()
        };
        let state = Mutex::new(std::mem::take(&mut state));
        let (events, received) = mpsc::channel();

        assert!(finish_request(
            &events,
            &state,
            Some(&policy),
            Some(1),
            DataEvent::Categories(Ok(Vec::new()))
        ));
        assert!(matches!(
            received.try_recv(),
            Ok(DataEvent::Categories(Ok(_)))
        ));
        assert!(state
            .lock()
            .unwrap()
            .cache
            .contains_key(&CacheKey::Categories));
    }

    #[test]
    fn failed_responses_are_not_cached() {
        let policy = Request::Topics.policy().unwrap();
        let state = Mutex::new(RequestState {
            generations: HashMap::from([(CancelKey::Topics, 1)]),
            in_flight: HashMap::from([(CacheKey::Topics, 1)]),
            ..RequestState::default()
        });
        let (events, received) = mpsc::channel();

        assert!(finish_request(
            &events,
            &state,
            Some(&policy),
            Some(1),
            DataEvent::Topics(Err("offline".to_owned()))
        ));
        assert!(matches!(received.try_recv(), Ok(DataEvent::Topics(Err(_)))));
        assert!(!state.lock().unwrap().cache.contains_key(&CacheKey::Topics));
    }
}
