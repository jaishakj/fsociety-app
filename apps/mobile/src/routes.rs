//! Native route model for all public storefront and Reality pages.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Shop,
    Product(String),
    Checkout,
    SignUp,
    SignIn,
    Account,
    AccountSetup,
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
        let path = path.split(['?', '#']).next().unwrap_or(path).trim_end_matches('/');
        match path {
            "" | "/" => Self::Home,
            "/shop" => Self::Shop,
            "/checkout" => Self::Checkout,
            "/sign-up" => Self::SignUp,
            "/sign-in" => Self::SignIn,
            "/account" => Self::Account,
            "/account/setup" => Self::AccountSetup,
            "/wishlist" => Self::Wishlist,
            "/privacy-policy" => Self::Privacy,
            "/terms-of-service" => Self::Terms,
            "/reality" => Self::Reality,
            "/reality/topics" => Self::Topics,
            "/reality/concepts" => Self::Concepts,
            _ if path.starts_with("/product/") => Self::Product(segment(path, "/product/")),
            _ if path.starts_with("/reality/topics/") => Self::TopicDetail(segment(path, "/reality/topics/")),
            _ if path.starts_with("/reality/concepts/") => Self::ConceptDetail(segment(path, "/reality/concepts/")),
            _ => Self::NotFound(path.to_owned()),
        }
    }

    pub fn path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::Shop => "/shop".into(),
            Self::Product(slug) => format!("/product/{slug}"),
            Self::Checkout => "/checkout".into(),
            Self::SignUp => "/sign-up".into(),
            Self::SignIn => "/sign-in".into(),
            Self::Account => "/account".into(),
            Self::AccountSetup => "/account/setup".into(),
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
            Self::Product(_) => "Product",
            Self::Checkout => "Checkout",
            Self::SignUp => "Create account",
            Self::SignIn => "Sign in",
            Self::Account => "Account",
            Self::AccountSetup => "Shipping details",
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
    path.strip_prefix(prefix).unwrap_or_default().trim_matches('/').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_requested_route_maps_to_a_native_destination() {
        let paths = [
            "/", "/shop", "/product/dress", "/checkout", "/sign-up", "/sign-in",
            "/account", "/account/setup", "/wishlist", "/privacy-policy", "/terms-of-service",
            "/reality", "/reality/topics", "/reality/topics/mind", "/reality/concepts",
            "/reality/concepts/example", "/unknown",
        ];
        for path in paths {
            assert_eq!(Route::parse(path).path(), path);
        }
    }

    #[test]
    fn detail_route_keeps_slug_and_ignores_query_parameters() {
        assert_eq!(Route::parse("/product/red-dress?size=M"), Route::Product("red-dress".into()));
    }
}
