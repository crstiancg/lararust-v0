use serde::Serialize;

/// What the signed-in user may do with a record, shared with the page as `can`.
#[derive(Serialize)]
pub struct Abilities {
    pub update: bool,
    pub delete: bool,
}
