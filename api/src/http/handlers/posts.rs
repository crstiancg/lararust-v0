use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{JoinValues, create, joined, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::http::Abilities;
use crate::models::{Featured, Post, PostPolicy, Product, Task, User};

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostState {
    Published,
    Draft,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    search: String,
    status: Option<PostState>,
}

#[laravel::input]
pub struct FeaturedProduct {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    position: i64,
    #[validate(max_length(255))]
    note: Option<String>,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(255), unique(Post::slug))]
    slug: String,
    #[validate(required)]
    body: String,
    // A `datetime-local` input submits no UTC offset, so it is read as UTC.
    #[fill(skip)]
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    published_at: Option<String>,
    #[fill(skip)]
    #[validate(max_items(50))]
    products: Option<Vec<FeaturedProduct>>,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(255), unique(Post::slug, ignore = route("post")))]
    slug: String,
    #[validate(required)]
    body: String,
    #[fill(skip)]
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    published_at: Option<String>,
    #[fill(skip)]
    #[validate(max_items(50))]
    products: Option<Vec<FeaturedProduct>>,
}

#[derive(db::FromRow, Serialize)]
struct ProductOption {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    post: Post,
    can: Abilities,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let state = filters.status.map(|state| match state {
        PostState::Published => !Post::published_at.is_null() & Post::published_at.le(now),
        PostState::Draft => Post::published_at.is_null() | Post::published_at.gt(now),
    });
    let search = (!filters.search.is_empty()).then(|| Post::title.contains(&filters.search));

    let posts = Post::query()
        .with(Post::author)
        .with_count((Post::products, Post::open_tasks))
        .filter(state)
        .filter(search)
        .order_by(Post::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    let mut abilities = Vec::new();
    for post in posts.items() {
        abilities.push(abilities_for(&user, post).await?);
    }
    let mut abilities = abilities.into_iter();
    let posts = posts.map(|post| Row {
        can: abilities.next().expect("an ability set for each post"),
        post,
    });

    let can_create = user.can(PostPolicy::create, ()).await?;

    Ok(inertia::render("Posts/Index", props! { posts, filters, can_create }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::create, ()).await?;

    let products = product_options().await?;

    Ok(inertia::render("Posts/Create", props! { products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let featured = featured_products(input.products.as_deref().unwrap_or_default())?;
    let published_at = parse_published_at(input.published_at.as_deref())?;

    db::transaction(async |_| {
        let post = create!(Post {
            author: &user,
            published_at,
            ..&input
        })
        .await?;

        post.products().sync(featured).await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "Post created.")?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Page> {
    post.load((
        Post::author,
        Post::products.query(|products| products.order_by(Featured::position)),
        Post::tasks.query(|tasks| tasks.with(Task::assignee).order_by(Task::id)),
    ))
    .await?;
    let can = abilities_for(&user, &post).await?;

    Ok(inertia::render("Posts/Show", props! { post, can }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    post.load(Post::products.query(|products| products.order_by(Featured::position)))
        .await?;
    let products = product_options().await?;

    Ok(inertia::render("Posts/Edit", props! { post, products }))
}

pub async fn update(mut post: Post, Valid(input): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    let featured = featured_products(input.products.as_deref().unwrap_or_default())?;
    let published_at = parse_published_at(input.published_at.as_deref())?;

    db::transaction(async |_| {
        update!(post { published_at, ..&input }).await?;

        post.products().sync(featured).await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "Post updated.")?;

    Ok(redirect!(show, &post))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    inertia::flash("toast", "Post deleted.")?;

    Ok(redirect!(index))
}

async fn abilities_for(user: &User, post: &Post) -> laravel::Result<Abilities> {
    Ok(Abilities {
        update: user.can(PostPolicy::update, post).await?,
        delete: user.can(PostPolicy::delete, post).await?,
    })
}

async fn product_options() -> laravel::Result<Vec<ProductOption>> {
    db::table("products")
        .select(["id", "name"])
        .order_by("name")
        .get()
        .await
}

fn parse_published_at(value: Option<&str>) -> laravel::Result<Option<Timestamp>> {
    let value = value.filter(|value| !value.is_empty());

    Ok(value.map(|value| format!("{value}:00Z").parse()).transpose()?)
}

fn featured_products(rows: &[FeaturedProduct]) -> laravel::Result<Vec<(u64, JoinValues<Featured>)>> {
    let mut seen = Vec::with_capacity(rows.len());

    for row in rows {
        if seen.contains(&row.product_id) {
            invalid!(products => "A product can be featured only once.");
        }
        seen.push(row.product_id);
    }

    Ok(rows
        .iter()
        .map(|row| {
            let note = row.note.clone().filter(|note| !note.is_empty());

            (
                row.product_id,
                joined!(Featured {
                    position: row.position,
                    note
                }),
            )
        })
        .collect())
}
