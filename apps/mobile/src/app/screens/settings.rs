use crate::app::{formatting::product_sizes_for_category, App};
use crate::{ids, images, routes};
use fsociety_store::{AppSettings, ProductSize, SortPreference};
use makepad_widgets::*;
use makepad_widgets::{ButtonWidgetRefExt, LabelWidgetRefExt};

fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    if bytes >= MIB {
        let tenths = (bytes * 10) / MIB;
        format!("{}.{} MiB", tenths / 10, tenths % 10)
    } else if bytes >= KIB {
        format!("{} KiB", bytes / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn to_api_size(size: &ProductSize) -> fsociety_api::ProductSize {
    match size {
        ProductSize::Xs => fsociety_api::ProductSize::Xs,
        ProductSize::S => fsociety_api::ProductSize::S,
        ProductSize::M => fsociety_api::ProductSize::M,
        ProductSize::L => fsociety_api::ProductSize::L,
        ProductSize::Xl => fsociety_api::ProductSize::Xl,
        ProductSize::Xxl => fsociety_api::ProductSize::Xxl,
    }
}

impl App {
    pub(in crate::app) fn default_size_for_product(
        &self,
        product: &fsociety_api::Product,
    ) -> Option<fsociety_api::ProductSize> {
        let preferred = to_api_size(self.persistent_state.settings.default_size.as_ref()?);
        let valid_sizes =
            product_sizes_for_category(&product.category.slug, &product.category.name);
        valid_sizes.contains(&preferred).then_some(preferred)
    }

    pub(in crate::app) fn render_settings(&mut self, cx: &mut Cx) {
        let settings = self.persistent_state.settings.clone();

        for (button_id, sort) in [
            (ids!(settings_sort_newest), SortPreference::Newest),
            (ids!(settings_sort_price_asc), SortPreference::PriceAsc),
            (ids!(settings_sort_price_desc), SortPreference::PriceDesc),
        ] {
            self.ui
                .button(cx, button_id)
                .set_open(cx, settings.default_sort == sort);
        }

        for (button_id, size) in [
            (ids!(settings_size_none), None),
            (ids!(settings_size_xs), Some(ProductSize::Xs)),
            (ids!(settings_size_s), Some(ProductSize::S)),
            (ids!(settings_size_m), Some(ProductSize::M)),
            (ids!(settings_size_l), Some(ProductSize::L)),
            (ids!(settings_size_xl), Some(ProductSize::Xl)),
            (ids!(settings_size_xxl), Some(ProductSize::Xxl)),
        ] {
            self.ui
                .button(cx, button_id)
                .set_open(cx, settings.default_size == size);
        }

        let toggles = [
            (
                ids!(settings_stock_toggle),
                "Hide Sold-Out Pieces",
                settings.hide_out_of_stock,
            ),
            (
                ids!(settings_badges_toggle),
                "Show Stock Badges",
                settings.show_stock_badges,
            ),
            (
                ids!(settings_restock_toggle),
                "Saved Stock & Restock Notes",
                settings.restock_watch_alerts,
            ),
            (
                ids!(settings_auto_bag_toggle),
                "Jump to Bag on Add",
                settings.auto_open_bag_on_add,
            ),
            (
                ids!(settings_rotation_toggle),
                "Rotate Home Category Each Launch",
                settings.rotate_home_category,
            ),
            (
                ids!(settings_recent_toggle),
                "Show Recently Viewed Shelf",
                settings.show_recently_viewed,
            ),
            (
                ids!(settings_mascots_toggle),
                "Interactive Live Mascots",
                settings.mascots_enabled,
            ),
            (
                ids!(settings_fireflies_toggle),
                "Ambient Fireflies & Glow",
                settings.ambient_fireflies,
            ),
            (
                ids!(settings_motion_toggle),
                "Reduced Motion & Solid Glass",
                settings.reduced_motion,
            ),
            (
                ids!(settings_greeting_toggle),
                "Time-of-Day Greeting",
                settings.show_greeting,
            ),
            (
                ids!(settings_milestones_toggle),
                "Collector Milestones on Account",
                settings.show_style_milestones,
            ),
            (
                ids!(settings_share_price_toggle),
                "Include Price in Share Links",
                settings.include_price_in_share,
            ),
        ];

        for (switch_id, label, active) in toggles {
            let widget = self.ui.widget(cx, switch_id);
            crate::controls::set_switch_state(cx, &widget, active, label, settings.reduced_motion);
        }

        let (cached_files, cached_bytes) = self
            .image_loader
            .as_ref()
            .map_or((0, 0), images::ImageLoader::cache_stats);
        let bag_count = self.persistent_state.cart.total_count();
        let saved_count = self.persistent_state.wishlist.items.len();
        let recent_viewed = self.persistent_state.recently_viewed.len();
        let recent_searches = self.persistent_state.recent_searches.len();
        let cache_summary = format!(
            "Image cache: {} item{} · {} used of {} limit\nBag: {} · Saved: {} · Viewed: {} · Searches: {}",
            cached_files,
            if cached_files == 1 { "" } else { "s" },
            format_bytes(cached_bytes),
            format_bytes(images::DISK_CACHE_LIMIT_BYTES),
            bag_count,
            saved_count,
            recent_viewed,
            recent_searches,
        );
        self.ui
            .label(cx, ids!(settings_cache_info))
            .set_text(cx, &cache_summary);

        let clear_cache_label = if cached_files == 0 {
            "Image Cache Empty".to_owned()
        } else {
            format!("Clear Image Cache ({cached_files})")
        };
        let clear_bag_label = if bag_count == 0 {
            "Bag Empty".to_owned()
        } else {
            format!("Clear Bag ({bag_count})")
        };
        let clear_saved_label = if saved_count == 0 {
            "Saved Empty".to_owned()
        } else {
            format!("Clear Saved ({saved_count})")
        };
        self.ui
            .widget(cx, ids!(settings_clear_cache_button))
            .set_text(cx, &clear_cache_label);
        self.ui
            .widget(cx, ids!(settings_clear_cache_button))
            .set_disabled(cx, cached_files == 0);
        self.ui
            .widget(cx, ids!(settings_clear_bag_button))
            .set_text(cx, &clear_bag_label);
        self.ui
            .widget(cx, ids!(settings_clear_bag_button))
            .set_disabled(cx, bag_count == 0);
        self.ui
            .widget(cx, ids!(settings_clear_wishlist_button))
            .set_text(cx, &clear_saved_label);
        self.ui
            .widget(cx, ids!(settings_clear_wishlist_button))
            .set_disabled(cx, saved_count == 0);
        let has_history = recent_viewed > 0 || recent_searches > 0;
        self.ui
            .widget(cx, ids!(settings_clear_history_button))
            .set_disabled(cx, !has_history);

        let account_label = self
            .account_user
            .as_ref()
            .map_or("Guest session", |user| user.email.as_str());
        let mode_label = if self.low_memory_mode {
            "Low-memory fallback (solid chrome)"
        } else {
            "Standard"
        };
        let system_info = format!(
            "App version: {}\nStorefront API: {}\nSession storage: Android Keystore\nRender mode: {}\nAccount: {}",
            env!("CARGO_PKG_VERSION"),
            fsociety_api::DEFAULT_BASE_URL,
            mode_label,
            account_label,
        );
        self.ui
            .label(cx, ids!(settings_system_info))
            .set_text(cx, &system_info);

        let last_crash = self
            .crash_log_path
            .as_deref()
            .and_then(crate::crash_log::read_last_crash);
        let crash_text = match last_crash.as_deref() {
            Some(log) => {
                let preview: String = log.chars().take(280).collect();
                format!("Last crash log (use Share / Copy for full text):\n{preview}")
            }
            None => "No crash recorded on this device.".to_owned(),
        };
        let has_crash = last_crash.is_some();
        self.ui
            .label(cx, ids!(settings_crash_log_text))
            .set_text(cx, &crash_text);
        self.ui
            .widget(cx, ids!(settings_copy_crash_button))
            .set_disabled(cx, !has_crash);
        self.ui
            .widget(cx, ids!(settings_clear_crash_button))
            .set_disabled(cx, !has_crash);
    }

    pub(in crate::app) fn render_legal(&mut self, cx: &mut Cx, route: &routes::Route) {
        let (eyebrow, heading, body) = match route {
            routes::Route::Terms => (
                "LEGAL / TERMS OF SERVICE",
                "Terms of Service",
                "FSOCIETY Mobile displays live product availability, pricing, and editorial Reality content from the FSOCIETY catalogue API.\n\n1. Catalogue Pricing & Stock\nPrices and stock quantities shown in the app come from the live FSOCIETY backend at the time each product is fetched. Local bag and saved items stored on your device do not reserve stock until an order is confirmed by the server.\n\n2. Order Placement & Payment\nCash on Delivery (COD) orders can be placed directly inside the app when signed in and your PIN code supports COD. Prepaid checkout (cards/UPI via Razorpay) is completed on the FSOCIETY web storefront. All discounts, shipping fees, COD fees, and final totals are confirmed by the server.\n\n3. Acceptable Use\nAutomated scraping, credential stuffing, or unauthorized API tampering is prohibited.",
            ),
            _ => (
                "LEGAL / PRIVACY POLICY",
                "Privacy Policy",
                "FSOCIETY Mobile is designed to minimize on-device and network data collection.\n\n1. Local App Storage\nYour shopping bag, saved wishlist items, launch category history, and App Settings are stored locally in an app-private JSON file on your device and are cleared when you clear app data or use the Clear buttons in Settings.\n\n2. Credentials & Shipping Profile\nWhen you sign in, session tokens are stored in Android Keystore encrypted storage and transmitted strictly over HTTPS to api-fsociety.vercel.app. Signing out clears local session tokens.\n\n3. Product Media Cache\nProduct photography is fetched from public HTTPS storage URLs and cached up to 128 MiB privately inside the app sandbox, with no third-party ad SDKs or analytics trackers.",
            ),
        };
        for (id, text) in [
            (ids!(legal_eyebrow), eyebrow),
            (ids!(legal_heading), heading),
            (ids!(legal_body), body),
        ] {
            self.ui.label(cx, id).set_text(cx, text);
        }
    }

    fn save_settings_with_status(&mut self, cx: &mut Cx, message: &str) {
        self.persist_state();
        self.render_settings(cx);
        self.ui
            .label(cx, ids!(settings_status))
            .set_text(cx, message);
    }

    fn invalidate_catalogue_for_filter_change(&mut self) {
        self.catalogue_page = 0;
        self.catalogue_total = 0;
        self.catalogue_products.clear();
        self.catalogue_items.clear();
        self.catalogue_loading_page = None;
        self.catalogue_retry_page = None;
    }

    pub(in crate::app) fn handle_settings_actions(
        &mut self,
        cx: &mut Cx,
        actions: &Actions,
    ) -> Option<routes::Route> {
        for (button_id, sort, label) in [
            (
                ids!(settings_sort_newest),
                SortPreference::Newest,
                "Default shop sort set to Newest.",
            ),
            (
                ids!(settings_sort_price_asc),
                SortPreference::PriceAsc,
                "Default shop sort set to Price: Low to High.",
            ),
            (
                ids!(settings_sort_price_desc),
                SortPreference::PriceDesc,
                "Default shop sort set to Price: High to Low.",
            ),
        ] {
            if self.ui.button(cx, button_id).clicked(actions) {
                if self.persistent_state.settings.default_sort != sort {
                    self.persistent_state.settings.default_sort = sort;
                    self.invalidate_catalogue_for_filter_change();
                    self.home_category_loaded = false;
                }
                self.save_settings_with_status(cx, label);
                return None;
            }
        }

        for (button_id, size, message) in [
            (
                ids!(settings_size_none),
                None,
                "Product size will prompt each time.",
            ),
            (
                ids!(settings_size_xs),
                Some(ProductSize::Xs),
                "Preferred apparel size set to XS.",
            ),
            (
                ids!(settings_size_s),
                Some(ProductSize::S),
                "Preferred apparel size set to S.",
            ),
            (
                ids!(settings_size_m),
                Some(ProductSize::M),
                "Preferred apparel size set to M.",
            ),
            (
                ids!(settings_size_l),
                Some(ProductSize::L),
                "Preferred apparel size set to L.",
            ),
            (
                ids!(settings_size_xl),
                Some(ProductSize::Xl),
                "Preferred apparel size set to XL.",
            ),
            (
                ids!(settings_size_xxl),
                Some(ProductSize::Xxl),
                "Preferred apparel size set to XXL.",
            ),
        ] {
            if self.ui.button(cx, button_id).clicked(actions) {
                self.persistent_state.settings.default_size = size;
                self.save_settings_with_status(cx, message);
                return None;
            }
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_stock_toggle)),
            actions,
        ) {
            self.persistent_state.settings.hide_out_of_stock = next;
            self.invalidate_catalogue_for_filter_change();
            self.home_category_loaded = false;
            self.render_shoes(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Hiding sold-out pieces in Shop and Home."
                } else {
                    "Showing all pieces including sold-out items."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_badges_toggle)),
            actions,
        ) {
            self.persistent_state.settings.show_stock_badges = next;
            self.render_catalogue_products(cx);
            self.render_home_dress_products(cx);
            self.render_shoes(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Stock status badges enabled on product cards."
                } else {
                    "Stock status badges hidden on product cards."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_restock_toggle)),
            actions,
        ) {
            self.persistent_state.settings.restock_watch_alerts = next;
            self.render_wishlist(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Live stock & low-stock notes enabled on Saved."
                } else {
                    "Live stock notes hidden on Saved."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_auto_bag_toggle)),
            actions,
        ) {
            self.persistent_state.settings.auto_open_bag_on_add = next;
            self.save_settings_with_status(
                cx,
                if next {
                    "Adding to bag will open your Bag immediately."
                } else {
                    "Adding to bag keeps you on the product page."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_rotation_toggle)),
            actions,
        ) {
            self.persistent_state.settings.rotate_home_category = next;
            self.home_category_loaded = false;
            self.home_category_tried_slugs.clear();
            self.save_settings_with_status(
                cx,
                if next {
                    "Home will spotlight a different category each launch."
                } else {
                    "Home spotlight locked to Dress category."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_recent_toggle)),
            actions,
        ) {
            self.persistent_state.settings.show_recently_viewed = next;
            self.render_recently_viewed(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Recently Viewed shelf enabled on Home."
                } else {
                    "Recently Viewed shelf hidden on Home."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_mascots_toggle)),
            actions,
        ) {
            self.persistent_state.settings.mascots_enabled = next;
            self.save_settings_with_status(
                cx,
                if next {
                    "Live mascots (HOPE, Kaiyo & Reality) enabled."
                } else {
                    "Live mascots hidden to save battery."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_fireflies_toggle)),
            actions,
        ) {
            self.persistent_state.settings.ambient_fireflies = next;
            self.save_settings_with_status(
                cx,
                if next {
                    "Ambient fireflies enabled."
                } else {
                    "Ambient fireflies disabled."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_motion_toggle)),
            actions,
        ) {
            self.persistent_state.settings.reduced_motion = next;
            self.sync_glass_surface_mode(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Reduced motion and solid chrome enabled."
                } else {
                    "Full animations and glass chrome enabled."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_greeting_toggle)),
            actions,
        ) {
            self.persistent_state.settings.show_greeting = next;
            self.save_settings_with_status(
                cx,
                if next {
                    "Time-of-day greeting shown on Account."
                } else {
                    "Time-of-day greeting hidden on Account."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_milestones_toggle)),
            actions,
        ) {
            self.persistent_state.settings.show_style_milestones = next;
            self.render_account_milestones(cx);
            self.save_settings_with_status(
                cx,
                if next {
                    "Collector Milestones card shown on Account."
                } else {
                    "Collector Milestones card hidden on Account."
                },
            );
            return None;
        }

        if let Some(next) = crate::controls::switch_changed(
            &self.ui.widget(cx, ids!(settings_share_price_toggle)),
            actions,
        ) {
            self.persistent_state.settings.include_price_in_share = next;
            self.save_settings_with_status(
                cx,
                if next {
                    "Product prices will be included when sharing."
                } else {
                    "Share links will omit product prices."
                },
            );
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_clear_cache_button))
            .clicked(actions)
        {
            let (removed, freed) = self
                .image_loader
                .as_ref()
                .map_or((0, 0), images::ImageLoader::clear_cache);
            self.loaded_image_urls.clear();
            self.image_targets.clear();
            self.render_settings(cx);
            self.ui.label(cx, ids!(settings_status)).set_text(
                cx,
                &format!(
                    "Cleared {removed} cached image{} ({}).",
                    if removed == 1 { "" } else { "s" },
                    format_bytes(freed),
                ),
            );
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_clear_history_button))
            .clicked(actions)
        {
            self.persistent_state.clear_recent_searches();
            self.persistent_state.clear_recently_viewed();
            self.persist_state();
            self.render_recently_viewed(cx);
            self.render_recent_searches(cx);
            self.render_settings(cx);
            self.ui
                .label(cx, ids!(settings_status))
                .set_text(cx, "Recently viewed items and search history cleared.");
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_clear_bag_button))
            .clicked(actions)
        {
            self.persistent_state.cart.items.clear();
            self.persist_state();
            self.render_bag(cx);
            self.render_settings(cx);
            self.ui
                .label(cx, ids!(settings_status))
                .set_text(cx, "Shopping bag cleared.");
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_clear_wishlist_button))
            .clicked(actions)
        {
            self.persistent_state.wishlist.items.clear();
            self.persist_state();
            self.render_wishlist(cx);
            if self.current_product.is_some() {
                self.render_product(cx);
            }
            self.render_settings(cx);
            self.ui
                .label(cx, ids!(settings_status))
                .set_text(cx, "Saved wishlist cleared.");
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_reset_button))
            .clicked(actions)
        {
            self.persistent_state.settings = AppSettings::default();
            self.invalidate_catalogue_for_filter_change();
            self.home_category_loaded = false;
            self.home_category_tried_slugs.clear();
            self.render_wishlist(cx);
            self.render_account_milestones(cx);
            self.save_settings_with_status(cx, "All settings restored to defaults.");
            return None;
        }

        if self
            .ui
            .button(cx, ids!(settings_copy_crash_button))
            .clicked(actions)
        {
            if let Some(log) = self
                .crash_log_path
                .as_deref()
                .and_then(crate::crash_log::read_last_crash)
            {
                cx.share_text(&log);
                self.ui
                    .label(cx, ids!(settings_status))
                    .set_text(cx, "Crash log ready to share or copy.");
            } else {
                self.ui
                    .label(cx, ids!(settings_status))
                    .set_text(cx, "No crash log recorded yet.");
            }
            return None;
        }
        if self
            .ui
            .button(cx, ids!(settings_clear_crash_button))
            .clicked(actions)
        {
            if let Some(path) = self.crash_log_path.as_deref() {
                crate::crash_log::clear_crash_log(path);
            }
            self.render_settings(cx);
            self.ui
                .label(cx, ids!(settings_status))
                .set_text(cx, "Saved crash log cleared.");
            return None;
        }
        if self
            .ui
            .button(cx, ids!(settings_privacy_button))
            .clicked(actions)
        {
            return Some(routes::Route::Privacy);
        }
        if self
            .ui
            .button(cx, ids!(settings_terms_button))
            .clicked(actions)
        {
            return Some(routes::Route::Terms);
        }
        if self
            .ui
            .button(cx, ids!(settings_back_button))
            .clicked(actions)
        {
            if !self.navigate_back(cx) {
                return Some(routes::Route::Account);
            }
            return None;
        }
        if self.ui.button(cx, ids!(legal_back_button)).clicked(actions) {
            if !self.navigate_back(cx) {
                return Some(routes::Route::Settings);
            }
            return None;
        }
        None
    }
}
