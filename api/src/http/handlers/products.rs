use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::Abilities;
use crate::models::{Post, Product, ProductPolicy, ProductStatus, Task, User};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    search: String,
    status: Option<ProductStatus>,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::create))]
pub struct StoreProduct {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255), unique(Product::slug))]
    slug: String,
    description: Option<String>,
    #[validate(required, decimal(0, 2), min_value(0.01))]
    price: Decimal,
    #[fill(skip)]
    #[validate(min_value(0))]
    stock: Option<i64>,
    #[fill(skip)]
    status: Option<ProductStatus>,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::update, route("product")))]
pub struct UpdateProduct {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255), unique(Product::slug, ignore = route("product")))]
    slug: String,
    description: Option<String>,
    #[validate(required, decimal(0, 2), min_value(0.01))]
    price: Decimal,
    #[fill(skip)]
    #[validate(min_value(0))]
    stock: Option<i64>,
    #[fill(skip)]
    status: Option<ProductStatus>,
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    product: Product,
    can: Abilities,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = (!filters.search.is_empty()).then(|| Product::name.contains(&filters.search));

    let products = Product::query()
        .with_count(Product::open_tasks)
        .filter(filters.status.map(|status| Product::status.eq(status)))
        .filter(search)
        .order_by(Product::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    let mut abilities = Vec::new();
    for product in products.items() {
        abilities.push(abilities_for(&user, product).await?);
    }
    let mut abilities = abilities.into_iter();
    let products = products.map(|product| Row {
        can: abilities.next().expect("an ability set for each product"),
        product,
    });

    let can_create = user.can(ProductPolicy::create, ()).await?;

    Ok(inertia::render(
        "Products/Index",
        props! { products, filters, can_create },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::create, ()).await?;

    Ok(inertia::render("Products/Create", ()))
}

pub async fn store(Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    create!(Product {
        stock: input.stock.unwrap_or(0),
        status: input.status.unwrap_or(ProductStatus::Draft),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Product created.")?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut product: Product) -> laravel::Result<Page> {
    product
        .load((
            Product::posts.query(|posts| posts.order_by(Post::title)),
            Product::tasks.query(|tasks| tasks.with(Task::assignee).order_by(Task::id)),
        ))
        .await?;
    let can = abilities_for(&user, &product).await?;

    Ok(inertia::render("Products/Show", props! { product, can }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::update, &product).await?;

    Ok(inertia::render("Products/Edit", props! { product }))
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    update!(product {
        stock: input.stock.unwrap_or(0),
        status: input.status.unwrap_or(ProductStatus::Draft),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Product updated.")?;

    Ok(redirect!(show, &product))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Redirect> {
    user.authorize(ProductPolicy::delete, &product).await?;

    product.delete().await?;

    inertia::flash("toast", "Product deleted.")?;

    Ok(redirect!(index))
}

async fn abilities_for(user: &User, product: &Product) -> laravel::Result<Abilities> {
    Ok(Abilities {
        update: user.can(ProductPolicy::update, product).await?,
        delete: user.can(ProductPolicy::delete, product).await?,
    })
}
