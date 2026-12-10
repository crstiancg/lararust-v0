use laravel::auth::policy;
use laravel::model::{BelongsTo, BelongsToMany, Faker, Hooks, IntoCreate, MorphMany, create, factory, join_row, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Product, Task, TaskStatus, User};

#[model(hooks)]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[belongs_to_many]
    pub products: BelongsToMany<Product, Featured>,
    #[morph_many(Task::taskable)]
    pub tasks: MorphMany<Task>,
    #[morph_many(Task::taskable, filter = Task::status.ne(TaskStatus::Done))]
    pub open_tasks: MorphMany<Task>,
}

// No foreign key can cascade to a polymorphic parent, so its tasks go with it here.
impl Hooks for Post {
    async fn deleting(&self) -> laravel::Result<()> {
        self.tasks().delete().await?;

        Ok(())
    }
}

/// A row of `post_product`: how a post features a product.
#[join_row(table = "post_product")]
pub struct Featured {
    pub position: i64,
    pub note: Option<String>,
}

/// Anyone signed in may write; only the author or an admin may change a post.
pub struct PostPolicy;

#[policy]
impl PostPolicy {
    fn before(user: &User) -> Option<bool> {
        user.is_admin.then_some(true)
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            author: User::factory(),
            title: fake.sentence(),
            slug: fake.unique().slug(),
            body: fake.sentence(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now().minus(1.day()).timestamp()))
    }

    pub fn scheduled(self) -> Self {
        self.state(|post, fake| post.published_at(fake.future(7.days())))
    }
}
