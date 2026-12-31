//! Local cart, wishlist, and transient search state.

use serde::{Deserialize, Serialize};

/// Monotonic token guard for discarding stale or out-of-order async completions.
///
/// Call [`RequestSeq::advance`] at dispatch (or [`RequestSeq::invalidate`] when
/// cancelling or resetting state such as sign-out or switching items), then
/// check completions with [`RequestSeq::is_current`] before applying results,
/// errors, or loading-state updates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RequestSeq(u64);

impl RequestSeq {
    /// Advance to a new non-zero token and return it for the dispatched request.
    pub fn advance(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(1).max(1);
        self.0
    }

    /// Invalidate any previously issued in-flight token without starting a request.
    pub fn invalidate(&mut self) {
        let _ = self.advance();
    }

    /// Return `true` only if `token` matches the most recently issued request.
    /// Token `0` is never considered current.
    pub fn is_current(&self, token: u64) -> bool {
        token != 0 && self.0 == token
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProductSize {
    Xs,
    S,
    M,
    L,
    Xl,
    Xxl,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CartItem {
    pub id: String,
    pub product_id: String,
    #[serde(default)]
    pub slug: Option<String>,
    pub name: String,
    pub price: String,
    pub currency: String,
    pub image: Option<String>,
    pub quantity: u32,
    pub category_slug: String,
    pub category_name: String,
    pub size: Option<ProductSize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cart {
    pub items: Vec<CartItem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CartError {
    InvalidQuantity,
    SizeRequired,
    VariantUnavailable,
    InsufficientStock,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantAvailability {
    pub size: ProductSize,
    pub active: bool,
    pub stock: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddProduct<'a> {
    pub id: &'a str,
    pub slug: Option<&'a str>,
    pub name: &'a str,
    pub price: &'a str,
    pub currency: &'a str,
    pub image: Option<&'a str>,
    pub category_slug: &'a str,
    pub category_name: &'a str,
    pub apparel: bool,
    pub variants: &'a [VariantAvailability],
}

impl Cart {
    pub fn add(
        &mut self,
        product: AddProduct<'_>,
        quantity: u32,
        size: Option<ProductSize>,
    ) -> Result<(), CartError> {
        if !(1..=99).contains(&quantity) {
            return Err(CartError::InvalidQuantity);
        }
        if product.apparel && size.is_none() {
            return Err(CartError::SizeRequired);
        }
        let existing = self
            .items
            .iter()
            .find(|item| item.product_id == product.id && item.size.as_ref() == size.as_ref())
            .map(|item| item.quantity)
            .unwrap_or(0);
        let new_total = existing
            .checked_add(quantity)
            .filter(|total| *total <= 99)
            .ok_or(CartError::InvalidQuantity)?;

        if let Some(size) = &size {
            if !product.variants.is_empty() {
                let Some(variant) = product
                    .variants
                    .iter()
                    .find(|variant| &variant.size == size)
                else {
                    return Err(CartError::VariantUnavailable);
                };
                if !variant.active {
                    return Err(CartError::VariantUnavailable);
                }
                if new_total > variant.stock {
                    return Err(CartError::InsufficientStock);
                }
            }
        }

        let line_id = size
            .as_ref()
            .map(|s| format!("{}:{}", product.id, size_key(s)))
            .unwrap_or_else(|| product.id.to_owned());
        if let Some(item) = self.items.iter_mut().find(|item| item.id == line_id) {
            item.quantity = new_total;
            if item.slug.is_none() {
                item.slug = product.slug.map(str::to_owned);
            }
        } else {
            self.items.push(CartItem {
                id: line_id,
                product_id: product.id.to_owned(),
                slug: product.slug.map(str::to_owned),
                name: product.name.to_owned(),
                price: product.price.to_owned(),
                currency: product.currency.to_owned(),
                image: product.image.map(str::to_owned),
                quantity,
                category_slug: product.category_slug.to_owned(),
                category_name: product.category_name.to_owned(),
                size,
            });
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) {
        self.items.retain(|item| item.id != id);
    }

    pub fn set_quantity(&mut self, id: &str, quantity: u32) {
        if quantity == 0 {
            self.remove(id);
        } else if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.quantity = quantity.min(99);
        }
    }

    pub fn total_count(&self) -> u32 {
        self.items
            .iter()
            .fold(0u32, |acc, item| acc.saturating_add(item.quantity))
    }
}

fn size_key(size: &ProductSize) -> &'static str {
    match size {
        ProductSize::Xs => "XS",
        ProductSize::S => "S",
        ProductSize::M => "M",
        ProductSize::L => "L",
        ProductSize::Xl => "XL",
        ProductSize::Xxl => "XXL",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WishlistItem {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub price: String,
    pub currency: String,
    pub image: Option<String>,
    pub category_slug: String,
    pub category_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wishlist {
    pub items: Vec<WishlistItem>,
}

impl Wishlist {
    pub fn toggle(&mut self, item: WishlistItem) {
        if self.items.iter().any(|current| current.id == item.id) {
            self.items.retain(|current| current.id != item.id);
        } else {
            self.items.insert(0, item);
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.items.retain(|current| current.id != id);
    }

    pub fn has(&self, id: &str) -> bool {
        self.items.iter().any(|item| item.id == id)
    }
}

/// The web search store persists only whether the modal is open; the query is
/// modal-local state and is intentionally not saved across app launches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchState {
    pub is_open: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortPreference {
    #[default]
    Newest,
    PriceAsc,
    PriceDesc,
}

impl SortPreference {
    pub fn as_api_param(self) -> &'static str {
        match self {
            Self::Newest => "newest",
            Self::PriceAsc => "price_asc",
            Self::PriceDesc => "price_desc",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub default_sort: SortPreference,
    pub default_size: Option<ProductSize>,
    pub hide_out_of_stock: bool,
    pub show_stock_badges: bool,
    pub rotate_home_category: bool,
    pub mascots_enabled: bool,
    pub ambient_fireflies: bool,
    pub reduced_motion: bool,
    pub show_greeting: bool,
    pub include_price_in_share: bool,
    pub show_recently_viewed: bool,
    pub auto_open_bag_on_add: bool,
    pub show_style_milestones: bool,
    pub restock_watch_alerts: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_sort: SortPreference::Newest,
            default_size: None,
            hide_out_of_stock: false,
            show_stock_badges: true,
            rotate_home_category: true,
            mascots_enabled: true,
            ambient_fireflies: true,
            reduced_motion: false,
            show_greeting: true,
            include_price_in_share: true,
            show_recently_viewed: true,
            auto_open_bag_on_add: false,
            show_style_milestones: true,
            restock_watch_alerts: true,
        }
    }
}

/// User-owned data saved together so a restart cannot restore only part of a
/// bag or wishlist update.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistentState {
    pub cart: Cart,
    pub wishlist: Wishlist,
    pub search: SearchState,
    pub last_home_category: Option<String>,
    pub last_route: Option<String>,
    pub recent_searches: Vec<String>,
    pub recently_viewed: Vec<WishlistItem>,
    pub explored_products: Vec<String>,
    pub settings: AppSettings,
    pub last_order_number: Option<String>,
    pub last_order_email: Option<String>,
}

const MAX_RECENT_SEARCHES: usize = 5;
const MAX_RECENTLY_VIEWED: usize = 10;
const MAX_EXPLORED_PRODUCTS: usize = 100;

impl PersistentState {
    pub fn push_explored_product(&mut self, product_id: &str) {
        let trimmed = product_id.trim();
        if trimmed.is_empty() {
            return;
        }
        self.explored_products.retain(|id| id != trimmed);
        self.explored_products.insert(0, trimmed.to_owned());
        self.explored_products.truncate(MAX_EXPLORED_PRODUCTS);
    }

    pub fn style_milestone_tier(&self) -> (&'static str, usize, usize, usize) {
        let explored = self.explored_products.len();
        let saved = self.wishlist.items.len();
        let bag = self.cart.total_count() as usize;
        let score = explored
            .saturating_add(saved.saturating_mul(2))
            .saturating_add(bag.saturating_mul(2));
        if score >= 25 {
            ("Archivist", explored, score, 25)
        } else if score >= 12 {
            ("Insider", explored, score, 25)
        } else if score >= 4 {
            ("Curator", explored, score, 12)
        } else {
            ("First Look", explored, score, 4)
        }
    }

    pub fn push_recent_search(&mut self, query: &str) {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_searches
            .retain(|entry| !entry.eq_ignore_ascii_case(trimmed));
        self.recent_searches.insert(0, trimmed.to_owned());
        self.recent_searches.truncate(MAX_RECENT_SEARCHES);
    }

    pub fn clear_recent_searches(&mut self) {
        self.recent_searches.clear();
    }

    pub fn push_recently_viewed(&mut self, item: WishlistItem) {
        self.recently_viewed
            .retain(|entry| entry.id != item.id && entry.slug != item.slug);
        self.recently_viewed.insert(0, item);
        self.recently_viewed.truncate(MAX_RECENTLY_VIEWED);
    }

    pub fn clear_recently_viewed(&mut self) {
        self.recently_viewed.clear();
    }
}

impl SearchState {
    pub fn open(&mut self) {
        self.is_open = true;
    }
    pub fn close(&mut self) {
        self.is_open = false;
    }
    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }
}

/// Load JSON from app-private storage. If the file exists but is unreadable or
/// corrupt, quarantine it to `<path>.corrupt` so launch recovers cleanly.
pub fn load_json_with_status<T: for<'de> Deserialize<'de> + Default>(
    path: &std::path::Path,
) -> (T, bool) {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (T::default(), false);
        }
        Err(_) => {
            quarantine_corrupt_file(path);
            return (T::default(), true);
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(value) => (value, false),
        Err(_) => {
            quarantine_corrupt_file(path);
            (T::default(), true)
        }
    }
}

fn quarantine_corrupt_file(path: &std::path::Path) {
    let corrupt_path = path.with_extension("json.corrupt");
    let _ = std::fs::rename(path, corrupt_path);
}

/// File-backed app-private state. The caller supplies Android's private files path.
pub fn load_json<T: for<'de> Deserialize<'de> + Default>(path: &std::path::Path) -> T {
    load_json_with_status(path).0
}

pub fn save_json<T: Serialize>(path: &std::path::Path, value: &T) -> std::io::Result<()> {
    use std::io::Write;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec(value).map_err(std::io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    let wrote = std::fs::File::create(&temporary).and_then(|mut file| {
        file.write_all(&bytes)?;
        file.sync_all()
    });
    if let Err(error) = wrote {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_FILE_ID: AtomicU64 = AtomicU64::new(0);

    fn product<'a>(variants: &'a [VariantAvailability]) -> AddProduct<'a> {
        AddProduct {
            id: "p1",
            slug: Some("dress-p1"),
            name: "Dress",
            price: "4500.00",
            currency: "INR",
            image: None,
            category_slug: "dresses",
            category_name: "Dresses",
            apparel: true,
            variants,
        }
    }

    #[test]
    fn apparel_requires_size_and_checks_variant_stock() {
        let mut cart = Cart::default();
        assert_eq!(
            cart.add(product(&[]), 1, None),
            Err(CartError::SizeRequired)
        );
        let variants = [VariantAvailability {
            size: ProductSize::M,
            active: true,
            stock: 2,
        }];
        cart.add(product(&variants), 2, Some(ProductSize::M))
            .unwrap();
        assert_eq!(
            cart.add(product(&variants), 1, Some(ProductSize::M)),
            Err(CartError::InsufficientStock)
        );
        assert_eq!(cart.total_count(), 2);
    }

    #[test]
    fn size_creates_a_distinct_cart_line_and_zero_removes_it() {
        let mut cart = Cart::default();
        cart.add(product(&[]), 1, Some(ProductSize::S)).unwrap();
        cart.add(product(&[]), 1, Some(ProductSize::M)).unwrap();
        assert_eq!(cart.items.len(), 2);
        let id = cart.items[0].id.clone();
        cart.set_quantity(&id, 0);
        assert_eq!(cart.items.len(), 1);
    }

    #[test]
    fn wishlist_toggles_snapshots() {
        let item = WishlistItem {
            id: "p1".into(),
            slug: "dress".into(),
            name: "Dress".into(),
            price: "1".into(),
            currency: "INR".into(),
            image: None,
            category_slug: "dresses".into(),
            category_name: "Dresses".into(),
        };
        let mut wishlist = Wishlist::default();
        wishlist.toggle(item.clone());
        assert!(wishlist.has("p1"));
        wishlist.toggle(item.clone());
        assert!(!wishlist.has("p1"));
        wishlist.toggle(item);
        assert!(wishlist.has("p1"));
        wishlist.remove("p1");
        assert!(!wishlist.has("p1"));
    }

    #[test]
    fn search_modal_state_is_ephemeral_and_toggleable() {
        let mut search = SearchState::default();
        assert!(!search.is_open);
        search.open();
        assert!(search.is_open);
        search.toggle();
        assert!(!search.is_open);
    }

    #[test]
    fn persistent_state_round_trips_and_recovers_from_corrupt_json() {
        let path = std::env::temp_dir().join(format!(
            "fsociety-store-{}-{}.json",
            std::process::id(),
            TEMP_FILE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, b"not valid json").unwrap();
        assert_eq!(
            load_json::<PersistentState>(&path),
            PersistentState::default()
        );

        let mut state = PersistentState::default();
        state
            .cart
            .add(product(&[]), 2, Some(ProductSize::M))
            .unwrap();
        state.search.open();
        save_json(&path, &state).unwrap();
        assert_eq!(load_json::<PersistentState>(&path), state);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn app_settings_defaults_and_round_trip() {
        let mut settings = AppSettings {
            default_sort: SortPreference::PriceAsc,
            default_size: Some(ProductSize::M),
            hide_out_of_stock: true,
            reduced_motion: true,
            ..AppSettings::default()
        };
        assert_eq!(settings.default_sort.as_api_param(), "price_asc");
        let encoded = serde_json::to_string(&settings).unwrap();
        let decoded: AppSettings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, settings);
        settings = AppSettings::default();
        assert!(settings.mascots_enabled);
        assert!(settings.ambient_fireflies);
        assert!(settings.rotate_home_category);
        assert!(settings.show_recently_viewed);
        assert!(!settings.auto_open_bag_on_add);
        assert!(settings.show_style_milestones);
        assert!(settings.restock_watch_alerts);
    }

    #[test]
    fn wishlist_inserts_newest_saved_items_first_and_milestones_progress() {
        let mut state = PersistentState::default();
        assert_eq!(state.style_milestone_tier(), ("First Look", 0, 0, 4));
        for idx in 0..14 {
            state.wishlist.toggle(WishlistItem {
                id: format!("id-{idx}"),
                slug: format!("slug-{idx}"),
                name: format!("Piece {idx}"),
                price: "500".into(),
                currency: "INR".into(),
                image: None,
                category_slug: "dress".into(),
                category_name: "Dress".into(),
            });
            state.push_explored_product(&format!("id-{idx}"));
        }
        assert_eq!(state.wishlist.items[0].id, "id-13");
        let (tier, explored, score, _) = state.style_milestone_tier();
        assert_eq!(explored, 14);
        assert_eq!(score, 42);
        assert_eq!(tier, "Archivist");
        let added = state.cart.add(product(&[]), 1, Some(ProductSize::M));
        assert_eq!(added, Ok(()));
        assert_eq!(state.cart.items[0].slug.as_deref(), Some("dress-p1"));
    }

    #[test]
    fn recent_history_deduplicates_and_caps_entries() {
        let mut state = PersistentState::default();
        for query in [
            "dress", "saree", "tops", "skirts", "Dress", "denim", "linen",
        ] {
            state.push_recent_search(query);
        }
        assert_eq!(
            state.recent_searches,
            vec!["linen", "denim", "Dress", "skirts", "tops"]
        );
        state.clear_recent_searches();
        assert!(state.recent_searches.is_empty());

        for idx in 0..12 {
            state.push_recently_viewed(WishlistItem {
                id: format!("p{idx}"),
                slug: format!("slug-{idx}"),
                name: format!("Item {idx}"),
                price: "100".into(),
                currency: "INR".into(),
                image: None,
                category_slug: "dress".into(),
                category_name: "Dress".into(),
            });
        }
        assert_eq!(state.recently_viewed.len(), 10);
        assert_eq!(state.recently_viewed[0].id, "p11");
    }

    #[test]
    fn corrupt_json_is_quarantined_and_legacy_state_loads_cleanly() {
        let path = std::env::temp_dir().join(format!(
            "fsociety-store-quarantine-{}-{}.json",
            std::process::id(),
            TEMP_FILE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let corrupt_path = path.with_extension("json.corrupt");
        let tmp_path = path.with_extension("json.tmp");
        let _ = std::fs::remove_file(&corrupt_path);
        let _ = std::fs::remove_file(&tmp_path);

        std::fs::write(&path, b"{\"cart\":{\"items\":[broken").unwrap();
        let (recovered, quarantined): (PersistentState, bool) = load_json_with_status(&path);
        assert!(quarantined);
        assert_eq!(recovered, PersistentState::default());
        assert!(corrupt_path.exists());
        assert!(!path.exists());

        std::fs::write(&path, b"{}").unwrap();
        let (legacy, was_corrupt): (PersistentState, bool) = load_json_with_status(&path);
        assert!(!was_corrupt);
        assert_eq!(legacy.last_route, None);

        let mut state = PersistentState {
            last_route: Some("/wishlist".into()),
            ..PersistentState::default()
        };
        for idx in 0..50 {
            let id = format!("bag-{idx}");
            state
                .cart
                .add(
                    AddProduct {
                        id: &id,
                        slug: Some(&id),
                        name: "Dress",
                        price: "100.00",
                        currency: "INR",
                        image: None,
                        category_slug: "dresses",
                        category_name: "Dresses",
                        apparel: false,
                        variants: &[],
                    },
                    1,
                    None,
                )
                .unwrap();
            state.wishlist.toggle(WishlistItem {
                id: format!("wish-{idx}"),
                slug: format!("wish-{idx}"),
                name: format!("Saved №{idx}"),
                price: "250.00".into(),
                currency: "INR".into(),
                image: None,
                category_slug: "dresses".into(),
                category_name: "Dresses".into(),
            });
        }
        save_json(&path, &state).unwrap();
        assert!(!tmp_path.exists());
        let (reloaded, reloaded_corrupt): (PersistentState, bool) = load_json_with_status(&path);
        assert!(!reloaded_corrupt);
        assert_eq!(reloaded.last_route.as_deref(), Some("/wishlist"));
        assert_eq!(reloaded.cart.items.len(), 50);
        assert_eq!(reloaded.wishlist.items.len(), 50);

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&corrupt_path);
        let _ = std::fs::remove_file(&tmp_path);
    }

    #[test]
    fn cart_add_enforces_99_limit_across_repeated_adds_and_total_count_saturates() {
        let mut cart = Cart::default();
        cart.add(product(&[]), 50, Some(ProductSize::M)).unwrap();
        assert_eq!(
            cart.add(product(&[]), 50, Some(ProductSize::M)),
            Err(CartError::InvalidQuantity)
        );
        assert_eq!(cart.total_count(), 50);

        cart.items.push(CartItem {
            id: "overflow-test".into(),
            product_id: "overflow-test".into(),
            slug: None,
            name: "Huge".into(),
            price: "1.00".into(),
            currency: "INR".into(),
            image: None,
            quantity: u32::MAX,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: None,
        });
        assert_eq!(cart.total_count(), u32::MAX);
    }

    #[test]
    fn load_json_handles_empty_null_and_wrong_type_payloads() {
        let path = std::env::temp_dir().join(format!(
            "fsociety-store-edge-{}-{}.json",
            std::process::id(),
            TEMP_FILE_ID.fetch_add(1, Ordering::Relaxed)
        ));
        for (payload, expect_quarantine) in [
            (b"".as_slice(), true),
            (b"null".as_slice(), true),
            (b"{\"cart\":123}".as_slice(), true),
            // serde_json allows an empty array for structs with #[serde(default)],
            // so it still safely decodes to Default without crashing.
            (b"[]".as_slice(), false),
        ] {
            std::fs::write(&path, payload).unwrap();
            let (state, quarantined): (PersistentState, bool) = load_json_with_status(&path);
            assert_eq!(quarantined, expect_quarantine, "payload={payload:?}");
            assert_eq!(state, PersistentState::default());
        }
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("json.corrupt"));
    }

    #[test]
    fn request_seq_rejects_zero_and_stale_tokens() {
        let mut seq = RequestSeq::default();
        assert!(!seq.is_current(0));
        assert!(!seq.is_current(1));

        let first = seq.advance();
        assert_eq!(first, 1);
        assert!(seq.is_current(first));
        assert!(!seq.is_current(0));

        let second = seq.advance();
        assert_eq!(second, 2);
        assert!(!seq.is_current(first));
        assert!(seq.is_current(second));
    }

    #[test]
    fn request_seq_invalidate_discards_in_flight_token() {
        let mut seq = RequestSeq::default();
        let in_flight = seq.advance();
        assert!(seq.is_current(in_flight));

        seq.invalidate();
        assert!(!seq.is_current(in_flight));

        let next = seq.advance();
        assert!(next > in_flight);
        assert!(seq.is_current(next));
    }

    #[test]
    fn request_seq_wraps_skipping_zero() {
        let mut seq = RequestSeq(u64::MAX);
        let wrapped = seq.advance();
        assert_eq!(wrapped, 1);
        assert!(seq.is_current(1));
        assert!(!seq.is_current(0));
        assert!(!seq.is_current(u64::MAX));
    }
}
