use rust_decimal::Decimal;
use std::str::FromStr;

#[cfg(test)]
pub(in crate::app) fn format_product_card(
    name: &str,
    currency: &str,
    price: &str,
    category: &str,
    description: Option<&str>,
) -> String {
    let description = description
        .unwrap_or("Discover this piece from the collection.")
        .trim();
    format!("{name}\n{currency} {price}  ·  {category}\n{description}")
}

pub(in crate::app) fn format_concept_detail(concept: &fsociety_api::Concept) -> String {
    let mut parts = vec![
        concept.summary.clone(),
        format!(
            "{} · {} · about {} min",
            concept.domain.name, concept.evidence_level, concept.estimated_reading_minutes
        ),
    ];
    for section in &concept.sections {
        parts.push(format!("{}\n{}", section.title, section.content));
    }
    if !concept.tags.is_empty() {
        parts.push(format!("Topics: {}", concept.tags.join(" · ")));
    }
    let sources = concept
        .sources
        .iter()
        .map(|source| {
            source
                .source
                .citation
                .as_deref()
                .filter(|citation| !citation.trim().is_empty())
                .or(source.source.url.as_deref())
                .unwrap_or(source.source.title.as_str())
                .to_owned()
        })
        .collect::<Vec<_>>();
    if !sources.is_empty() {
        parts.push(format!("Sources\n{}", sources.join("\n")));
    }
    parts.join("\n\n")
}

pub(in crate::app) fn size_label(size: &fsociety_api::ProductSize) -> &'static str {
    match size {
        fsociety_api::ProductSize::Xs => "XS",
        fsociety_api::ProductSize::S => "S",
        fsociety_api::ProductSize::M => "M",
        fsociety_api::ProductSize::L => "L",
        fsociety_api::ProductSize::Xl => "XL",
        fsociety_api::ProductSize::Xxl => "XXL",
    }
}

pub(crate) fn cart_size_label(size: &fsociety_store::ProductSize) -> &'static str {
    match size {
        fsociety_store::ProductSize::Xs => "XS",
        fsociety_store::ProductSize::S => "S",
        fsociety_store::ProductSize::M => "M",
        fsociety_store::ProductSize::L => "L",
        fsociety_store::ProductSize::Xl => "XL",
        fsociety_store::ProductSize::Xxl => "XXL",
    }
}

pub(in crate::app) fn product_sizes_for_category(
    category_slug: &str,
    category_name: &str,
) -> &'static [fsociety_api::ProductSize] {
    use fsociety_api::ProductSize::{Xl, Xs, Xxl, L, M, S};

    const DRESS_SIZES: [fsociety_api::ProductSize; 6] = [Xs, S, M, L, Xl, Xxl];
    const APPAREL_SIZES: [fsociety_api::ProductSize; 5] = [S, M, L, Xl, Xxl];
    const NO_SIZES: [fsociety_api::ProductSize; 0] = [];

    let normalized = format!("{category_slug} {category_name}").to_ascii_lowercase();
    let words = normalized
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let footwear_words = [
        "footwear",
        "footwears",
        "shoe",
        "shoes",
        "sneaker",
        "sneakers",
        "trainer",
        "trainers",
        "boot",
        "boots",
        "sandal",
        "sandals",
        "slipper",
        "slippers",
        "heel",
        "heels",
        "flat",
        "flats",
    ];
    let is_footwear = words.iter().any(|word| footwear_words.contains(word))
        || words
            .windows(2)
            .any(|pair| pair[0] == "foot" && matches!(pair[1], "wear" | "wears"));
    if is_footwear {
        &NO_SIZES
    } else if words
        .iter()
        .any(|word| matches!(*word, "dress" | "dresses"))
    {
        &DRESS_SIZES
    } else {
        &APPAREL_SIZES
    }
}

fn checked_line_total(item: &fsociety_store::CartItem) -> Option<Decimal> {
    let unit = Decimal::from_str(&item.price).ok()?;
    if unit < Decimal::ZERO {
        return None;
    }
    unit.checked_mul(Decimal::from(item.quantity))
}

pub(crate) fn bag_line_total_text(item: &fsociety_store::CartItem) -> String {
    match checked_line_total(item) {
        Some(line_total) => format!("{} {line_total:.2}", item.currency),
        None => format!("{} —", item.currency),
    }
}

pub(in crate::app) fn format_bag_subtotal(items: &[fsociety_store::CartItem]) -> String {
    let mut totals = Vec::<(String, Option<Decimal>)>::new();
    for item in items {
        let line_total = checked_line_total(item);
        if let Some((_, total)) = totals
            .iter_mut()
            .find(|(currency, _)| currency == &item.currency)
        {
            *total = match (*total, line_total) {
                (Some(acc), Some(add)) => acc.checked_add(add),
                _ => None,
            };
        } else {
            totals.push((item.currency.clone(), line_total));
        }
    }
    totals
        .iter()
        .map(|(currency, total)| match total {
            Some(value) => format!("{currency} {value:.2}"),
            None => format!("{currency} —"),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}
