#![allow(dead_code)]

use app::models::Featured;
use laravel::model::{JoinValues, joined};

/// Join row for the nth product a post features: positions run 1, 2, 3...
pub fn in_order(index: usize) -> JoinValues<Featured> {
    joined!(Featured {
        position: index as i64 + 1
    })
}

/// A product form that passes validation; `overrides` replace its fields.
pub fn valid_product<'a>(overrides: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut form = vec![
        ("name", "Mechanical Keyboard"),
        ("slug", "mechanical-keyboard"),
        ("description", "Clicky."),
        ("price", "89.90"),
        ("stock", "12"),
        ("status", "active"),
    ];

    for &(field, value) in overrides {
        form.retain(|&(name, _)| name != field);
        form.push((field, value));
    }

    form
}

/// The same form without the listed fields.
pub fn product_without<'a>(fields: &[&str]) -> Vec<(&'a str, &'a str)> {
    let mut form = valid_product(&[]);
    form.retain(|&(name, _)| !fields.contains(&name));

    form
}

pub type Form = Vec<(String, String)>;

/// A post form that passes validation; `overrides` replace its fields.
pub fn valid_post(overrides: &[(&str, &str)]) -> Form {
    let mut form: Form = [
        ("title", "Keyboard Roundup"),
        ("slug", "keyboard-roundup"),
        ("body", "Our favourite keyboards."),
    ]
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .into();

    for &(field, value) in overrides {
        form.retain(|(name, _)| name != field);
        form.push((field.to_owned(), value.to_owned()));
    }

    form
}

/// Adds a featured product row to a post form, at the next free index.
pub fn featuring(mut form: Form, product_id: impl ToString, position: &str, note: &str) -> Form {
    let index = form.iter().filter(|(name, _)| name.ends_with("[product_id]")).count();

    form.push((format!("products[{index}][product_id]"), product_id.to_string()));
    form.push((format!("products[{index}][position]"), position.to_owned()));
    form.push((format!("products[{index}][note]"), note.to_owned()));

    form
}

/// A task form that passes validation; `overrides` replace its fields.
pub fn valid_task(taskable_type: &str, taskable_id: impl ToString, overrides: &[(&str, &str)]) -> Form {
    let mut form: Form = vec![
        ("title".to_owned(), "Review copy".to_owned()),
        ("taskable_type".to_owned(), taskable_type.to_owned()),
        ("taskable_id".to_owned(), taskable_id.to_string()),
    ];

    for &(field, value) in overrides {
        form.retain(|(name, _)| name != field);
        form.push((field.to_owned(), value.to_owned()));
    }

    form
}
