//! Native route model for all public storefront and Reality pages.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Home,
    Shop,
    Shoes,
    Reality,
    Account,
}

#[derive(Clone, Debug)]
pub struct NavigationState {
    active_tab: Tab,
    stacks: HashMap<Tab, Vec<Route>>,
}

impl Default for NavigationState {
    fn default() -> Self {
        Self {
            active_tab: Tab::Home,
            stacks: HashMap::from([
                (Tab::Home, vec![Route::Home]),
                (Tab::Shop, vec![Route::Shop]),
                (Tab::Shoes, vec![Route::Shoes]),
                (Tab::Reality, vec![Route::Reality]),
                (Tab::Account, vec![Route::Account]),
            ]),
        }
    }
}

impl NavigationState {
    pub fn push(&mut self, route: Route) -> Route {
        let keep_shoes_tab = self.active_tab == Tab::Shoes && matches!(route, Route::Product(_));
        if !keep_shoes_tab {
            if let Some(tab) = tab_for_route(&route) {
                self.active_tab = tab;
                if route == tab.root() {
                    let stack = self.stacks.entry(tab).or_insert_with(|| vec![tab.root()]);
                    stack.truncate(1);
                    return route;
                }
            }
        }
        let stack = self.stacks.entry(self.active_tab).or_default();
        if stack.last() != Some(&route) {
            stack.push(route.clone());
        }
        route
    }

    pub fn select_tab(&mut self, tab: Tab) -> Route {
        let stack = self.stacks.entry(tab).or_insert_with(|| vec![tab.root()]);
        if self.active_tab == tab {
            stack.truncate(1);
        }
        self.active_tab = tab;
        stack.last().cloned().unwrap_or_else(|| tab.root())
    }

    pub fn active_tab(&self) -> Tab {
        self.active_tab
    }

    pub fn back(&mut self) -> Option<Route> {
        let stack = self.stacks.entry(self.active_tab).or_default();
        if stack.len() > 1 {
            stack.pop();
            return stack.last().cloned();
        }
        if self.active_tab != Tab::Home {
            self.active_tab = Tab::Home;
            return self
                .stacks
                .get(&Tab::Home)
                .and_then(|stack| stack.last())
                .cloned();
        }
        None
    }
}

impl Tab {
    fn root(self) -> Route {
        match self {
            Self::Home => Route::Home,
            Self::Shop => Route::Shop,
            Self::Shoes => Route::Shoes,
            Self::Reality => Route::Reality,
            Self::Account => Route::Account,
        }
    }
}

fn tab_for_route(route: &Route) -> Option<Tab> {
    match route {
        Route::Home => Some(Tab::Home),
        Route::Shoes => Some(Tab::Shoes),
        Route::Shop | Route::Product(_) | Route::Checkout | Route::Payment | Route::Wishlist => {
            Some(Tab::Shop)
        }
        Route::Reality
        | Route::Topics
        | Route::TopicDetail(_)
        | Route::Concepts
        | Route::ConceptDetail(_) => Some(Tab::Reality),
        Route::SignUp
        | Route::SignIn
        | Route::Account
        | Route::AccountSetup
        | Route::OrderTrack
        | Route::Settings => Some(Tab::Account),
        Route::Privacy | Route::Terms | Route::NotFound(_) => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Home,
    Shop,
    Shoes,
    Product(String),
    Checkout,
    Payment,
    SignUp,
    SignIn,
    Account,
    AccountSetup,
    OrderTrack,
    Settings,
    Wishlist,
    Privacy,
    Terms,
    Reality,
    Topics,
    TopicDetail(String),
    Concepts,
    ConceptDetail(String),
    NotFound(String),
}

impl Route {
    pub fn parse(path: &str) -> Self {
        let path = path
            .split(['?', '#'])
            .next()
            .unwrap_or(path)
            .trim_end_matches('/');
        match path {
            "" | "/" => Self::Home,
            "/shop" => Self::Shop,
            "/shoes" => Self::Shoes,
            "/checkout" => Self::Checkout,
            "/payment" => Self::Payment,
            "/sign-up" => Self::SignUp,
            "/sign-in" => Self::SignIn,
            "/account" => Self::Account,
            "/account/setup" => Self::AccountSetup,
            "/orders/track" => Self::OrderTrack,
            "/settings" => Self::Settings,
            "/wishlist" => Self::Wishlist,
            "/privacy-policy" => Self::Privacy,
            "/terms-of-service" => Self::Terms,
            "/reality" => Self::Reality,
            "/reality/topics" => Self::Topics,
            "/reality/concepts" => Self::Concepts,
            _ if path.starts_with("/product/") => Self::Product(segment(path, "/product/")),
            _ if path.starts_with("/reality/topics/") => {
                Self::TopicDetail(segment(path, "/reality/topics/"))
            }
            _ if path.starts_with("/reality/concepts/") => {
                Self::ConceptDetail(segment(path, "/reality/concepts/"))
            }
            _ => Self::NotFound(path.to_owned()),
        }
    }

    pub fn path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::Shop => "/shop".into(),
            Self::Shoes => "/shoes".into(),
            Self::Product(slug) => format!("/product/{slug}"),
            Self::Checkout => "/checkout".into(),
            Self::Payment => "/payment".into(),
            Self::SignUp => "/sign-up".into(),
            Self::SignIn => "/sign-in".into(),
            Self::Account => "/account".into(),
            Self::AccountSetup => "/account/setup".into(),
            Self::OrderTrack => "/orders/track".into(),
            Self::Settings => "/settings".into(),
            Self::Wishlist => "/wishlist".into(),
            Self::Privacy => "/privacy-policy".into(),
            Self::Terms => "/terms-of-service".into(),
            Self::Reality => "/reality".into(),
            Self::Topics => "/reality/topics".into(),
            Self::TopicDetail(slug) => format!("/reality/topics/{slug}"),
            Self::Concepts => "/reality/concepts".into(),
            Self::ConceptDetail(slug) => format!("/reality/concepts/{slug}"),
            Self::NotFound(path) => path.clone(),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Shop => "Shop",
            Self::Shoes => "Kicks",
            Self::Product(_) => "Product",
            Self::Checkout => "Checkout",
            Self::Payment => "Payment",
            Self::SignUp => "Create account",
            Self::SignIn => "Sign in",
            Self::Account => "Account",
            Self::AccountSetup => "Shipping details",
            Self::OrderTrack => "Track order",
            Self::Settings => "Settings",
            Self::Wishlist => "Wishlist",
            Self::Privacy => "Privacy policy",
            Self::Terms => "Terms of service",
            Self::Reality => "Reality",
            Self::Topics => "Topics",
            Self::TopicDetail(_) => "Topic",
            Self::Concepts => "Concepts",
            Self::ConceptDetail(_) => "Concept",
            Self::NotFound(_) => "Page not found",
        }
    }
}

fn segment(path: &str, prefix: &str) -> String {
    path.strip_prefix(prefix)
        .unwrap_or_default()
        .trim_matches('/')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_requested_route_maps_to_a_native_destination() {
        let paths = [
            "/",
            "/shop",
            "/shoes",
            "/product/dress",
            "/checkout",
            "/payment",
            "/sign-up",
            "/sign-in",
            "/account",
            "/account/setup",
            "/orders/track",
            "/settings",
            "/wishlist",
            "/privacy-policy",
            "/terms-of-service",
            "/reality",
            "/reality/topics",
            "/reality/topics/mind",
            "/reality/concepts",
            "/reality/concepts/example",
            "/unknown",
        ];
        for path in paths {
            assert_eq!(Route::parse(path).path(), path);
        }
    }

    #[test]
    fn detail_route_keeps_slug_and_ignores_query_parameters() {
        assert_eq!(
            Route::parse("/product/red-dress?size=M"),
            Route::Product("red-dress".into())
        );
    }

    #[test]
    fn tab_stacks_restore_detail_routes_and_active_tab_pops_to_root() {
        let mut navigation = NavigationState::default();
        navigation.push(Route::Product("red-dress".into()));
        assert_eq!(navigation.select_tab(Tab::Reality), Route::Reality);
        assert_eq!(
            navigation.select_tab(Tab::Shop),
            Route::Product("red-dress".into())
        );
        assert_eq!(navigation.select_tab(Tab::Shop), Route::Shop);
    }

    #[test]
    fn back_pops_the_active_stack_then_returns_to_home() {
        let mut navigation = NavigationState::default();
        navigation.push(Route::Concepts);
        navigation.push(Route::ConceptDetail("evidence".into()));
        assert_eq!(navigation.back(), Some(Route::Concepts));
        assert_eq!(navigation.back(), Some(Route::Reality));
        assert_eq!(navigation.back(), Some(Route::Home));
        assert_eq!(navigation.back(), None);
    }

    #[test]
    fn payment_route_returns_to_the_bag_with_system_back() {
        let mut navigation = NavigationState::default();
        navigation.push(Route::Checkout);
        navigation.push(Route::Payment);

        assert_eq!(navigation.back(), Some(Route::Checkout));
        assert_eq!(Route::parse("/payment"), Route::Payment);
    }

    #[test]
    fn shoes_tab_preserves_back_stack_for_opened_footwear() {
        let mut navigation = NavigationState::default();
        assert_eq!(navigation.select_tab(Tab::Shoes), Route::Shoes);
        navigation.push(Route::Product("cyber-runner".into()));
        assert_eq!(navigation.active_tab(), Tab::Shoes);
        assert_eq!(navigation.back(), Some(Route::Shoes));
    }
}
