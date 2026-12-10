use laravel::auth::policy;
use laravel::model::{BelongsToMany, Faker, Hooks, IntoCreate, MorphMany, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Featured, Post, Task, TaskStatus, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    Draft,
    Active,
    Archived,
}

#[model(hooks)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: Decimal,
    #[default]
    pub stock: i64,
    #[default]
    pub status: ProductStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post, Featured>,
    #[morph_many(Task::taskable)]
    pub tasks: MorphMany<Task>,
    #[morph_many(Task::taskable, filter = Task::status.ne(TaskStatus::Done))]
    pub open_tasks: MorphMany<Task>,
}

// No foreign key can cascade to a polymorphic parent, so its tasks go with it here.
impl Hooks for Product {
    async fn deleting(&self) -> laravel::Result<()> {
        self.tasks().delete().await?;

        Ok(())
    }
}

/// Browsing is open to any logged-in user; changes are for administrators.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin
    }

    pub fn update(user: &User, _product: &Product) -> bool {
        user.is_admin
    }

    pub fn delete(user: &User, _product: &Product) -> bool {
        user.is_admin
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(3),
            slug: fake.unique().slug(),
            description: fake.sentence(),
            price: fake.decimal(1..=999, 2),
            stock: fake.number(0..=100),
            status: ProductStatus::Draft,
        })
    }

    pub fn active(self) -> Self {
        self.state(|product, _| product.status(ProductStatus::Active))
    }

    pub fn archived(self) -> Self {
        self.state(|product, _| product.status(ProductStatus::Archived))
    }
}
