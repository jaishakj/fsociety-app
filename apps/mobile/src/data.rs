//! Single background I/O lane for typed backend operations. Callers submit
//! commands from the UI thread and drain results from the returned receiver.

use fsociety_api::{
    ApiClient, AuthSession, CartQuote, CartQuoteRequest, Category, Concept,
    ConceptFilters, ConceptListResponse, ConceptRelation, CustomerCart, Domain,
    Product, ProductFilters, ProductListResponse, RegisterRequest,
    ReplaceCartRequest, ShippingProfile, User,
};
use std::sync::mpsc;

enum Request {
    Products(ProductFilters),
    Product(String),
    Categories,
    Topics,
    Concepts(ConceptFilters),
    Concept(String),
    Related(String),
    SignIn { email: String, password: String },
    SignUp(RegisterRequest),
    Account,
    Profile,
    SaveProfile(ShippingProfile),
    Quote(CartQuoteRequest),
    CustomerCart,
    ReplaceCart(ReplaceCartRequest),
    ClearCart,
    SignOut,
}

#[derive(Debug)]
pub enum DataEvent {
    Products(Result<ProductListResponse, String>),
    Product(Result<Product, String>),
    Categories(Result<Vec<Category>, String>),
    Topics(Result<Vec<Domain>, String>),
    Concepts(Result<ConceptListResponse, String>),
    Concept(Result<Concept, String>),
    Related(Result<Vec<ConceptRelation>, String>),
    SignedIn(Result<User, String>),
    SignedUp(Result<User, String>),
    Account(Result<User, String>),
    Profile(Result<ShippingProfile, String>),
    ProfileSaved(Result<ShippingProfile, String>),
    Quote(Result<CartQuote, String>),
    CustomerCart(Result<CustomerCart, String>),
    CartReplaced(Result<CustomerCart, String>),
    CartCleared(Result<(), String>),
    SignedOut(Result<(), String>),
}

pub struct DataWorker {
    requests: mpsc::SyncSender<Request>,
    pub events: mpsc::Receiver<DataEvent>,
}

impl DataWorker {
    pub fn new() -> Self {
        let (request_tx, request_rx) = mpsc::sync_channel(32);
        let (event_tx, event_rx) = mpsc::sync_channel(32);
        std::thread::Builder::new()
            .name("fsociety-api".to_owned())
            .spawn(move || run(request_rx, event_tx))
            .expect("API worker thread creation failed");
        Self { requests: request_tx, events: event_rx }
    }

    fn submit(&self, request: Request) -> Result<(), String> {
        self.requests.try_send(request).map_err(|error| match error {
            mpsc::TrySendError::Full(_) => "API request queue is full".to_owned(),
            mpsc::TrySendError::Disconnected(_) => "API worker is unavailable".to_owned(),
        })
    }

    pub fn products(&self, filters: ProductFilters) -> Result<(), String> { self.submit(Request::Products(filters)) }
    pub fn product(&self, slug: impl Into<String>) -> Result<(), String> { self.submit(Request::Product(slug.into())) }
    pub fn categories(&self) -> Result<(), String> { self.submit(Request::Categories) }
    pub fn topics(&self) -> Result<(), String> { self.submit(Request::Topics) }
    pub fn concepts(&self, filters: ConceptFilters) -> Result<(), String> { self.submit(Request::Concepts(filters)) }
    pub fn concept(&self, slug: impl Into<String>) -> Result<(), String> { self.submit(Request::Concept(slug.into())) }
    pub fn related(&self, slug: impl Into<String>) -> Result<(), String> { self.submit(Request::Related(slug.into())) }
    pub fn sign_in(&self, email: String, password: String) -> Result<(), String> { self.submit(Request::SignIn { email, password }) }
    pub fn sign_up(&self, input: RegisterRequest) -> Result<(), String> { self.submit(Request::SignUp(input)) }
    pub fn account(&self) -> Result<(), String> { self.submit(Request::Account) }
    pub fn profile(&self) -> Result<(), String> { self.submit(Request::Profile) }
    pub fn save_profile(&self, profile: ShippingProfile) -> Result<(), String> { self.submit(Request::SaveProfile(profile)) }
    pub fn quote(&self, request: CartQuoteRequest) -> Result<(), String> { self.submit(Request::Quote(request)) }
    pub fn customer_cart(&self) -> Result<(), String> { self.submit(Request::CustomerCart) }
    pub fn replace_cart(&self, request: ReplaceCartRequest) -> Result<(), String> { self.submit(Request::ReplaceCart(request)) }
    pub fn clear_cart(&self) -> Result<(), String> { self.submit(Request::ClearCart) }
    pub fn sign_out(&self) -> Result<(), String> { self.submit(Request::SignOut) }
}

impl Default for DataWorker {
    fn default() -> Self { Self::new() }
}

fn run(requests: mpsc::Receiver<Request>, events: mpsc::SyncSender<DataEvent>) {
    let api = match ApiClient::new(None) {
        Ok(api) => api,
        Err(error) => {
            let _ = events.send(DataEvent::Products(Err(error.to_string())));
            return;
        }
    };
    let auth = AuthSession::new(api.clone()).ok();
    while let Ok(request) = requests.recv() {
        let event = match request {
            Request::Products(filters) => DataEvent::Products(api.products(&filters).map_err(err)),
            Request::Product(slug) => DataEvent::Product(api.product(&slug).map_err(err)),
            Request::Categories => DataEvent::Categories(api.categories().map_err(err)),
            Request::Topics => DataEvent::Topics(api.topics().map_err(err)),
            Request::Concepts(filters) => DataEvent::Concepts(api.concepts(&filters).map_err(err)),
            Request::Concept(slug) => DataEvent::Concept(api.concept(&slug).map_err(err)),
            Request::Related(slug) => DataEvent::Related(api.related_concepts(&slug).map_err(err)),
            Request::SignIn { email, password } => DataEvent::SignedIn(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.sign_in(&email, &password).map_err(err))),
            Request::SignUp(input) => DataEvent::SignedUp(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.sign_up(&input.email, &input.password, input.display_name).map_err(err))),
            Request::Account => DataEvent::Account(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.me().map_err(err))),
            Request::Profile => DataEvent::Profile(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.shipping_profile().map_err(err))),
            Request::SaveProfile(profile) => DataEvent::ProfileSaved(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.save_shipping_profile(&profile).map_err(err))),
            Request::Quote(request) => DataEvent::Quote(api.quote(&request).map_err(err)),
            Request::CustomerCart => DataEvent::CustomerCart(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.customer_cart().map_err(err))),
            Request::ReplaceCart(request) => DataEvent::CartReplaced(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.replace_customer_cart(&request).map_err(err))),
            Request::ClearCart => DataEvent::CartCleared(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.get_token().map_err(err))
                .and_then(|token| token.ok_or_else(|| "Please sign in to continue.".to_owned()))
                .and_then(|_| api.clear_customer_cart().map_err(err))),
            Request::SignOut => DataEvent::SignedOut(auth
                .as_ref().ok_or_else(auth_unavailable)
                .and_then(|auth| auth.sign_out().map_err(err))),
        };
        if events.send(event).is_err() { return; }
    }
}

fn err(error: impl ToString) -> String { error.to_string() }
fn auth_unavailable() -> String { "Secure sign-in storage could not be initialized.".to_owned() }
