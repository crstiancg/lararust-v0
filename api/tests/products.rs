mod common;

use app::models::{Post, Product, ProductStatus, Task, User};
use common::{in_order, product_without, valid_product};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

#[laravel::test]
async fn the_products_index_lists_products(app: Application) -> laravel::Result<()> {
    Product::factory().count(3).create().await?;

    app.get("/products")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Index")
        .equals("products.total", 3);

    Ok(())
}

#[laravel::test]
async fn the_products_index_is_paginated(app: Application) -> laravel::Result<()> {
    Product::factory().count(12).create().await?;

    app.get("/products")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("products.per_page", 10)
        .equals("products.total", 12)
        .equals("products.last_page", 2)
        .has_count("products.data", 10);

    Ok(())
}

#[laravel::test]
async fn the_products_index_orders_the_newest_first(app: Application) -> laravel::Result<()> {
    let first = Product::factory().create().await?;
    let second = Product::factory().create().await?;

    app.get("/products")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("products.data.0.id", second.id)
        .equals("products.data.1.id", first.id);

    Ok(())
}

#[laravel::test]
async fn the_products_index_filters_by_status(app: Application) -> laravel::Result<()> {
    Product::factory().active().count(2).create().await?;
    Product::factory().archived().create().await?;

    app.get("/products?status=active")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("products.total", 2)
        .equals("filters.status", "active");

    Ok(())
}

#[laravel::test]
async fn the_products_index_ignores_an_unknown_status(app: Application) -> laravel::Result<()> {
    Product::factory().count(2).create().await?;

    app.get("/products?status=published")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("products.total", 2)
        .equals("filters.status", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_products_index_keeps_the_filters_in_the_page_links(app: Application) -> laravel::Result<()> {
    Product::factory().active().count(12).create().await?;

    app.get("/products?status=active&search=a")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .satisfies("products.next_page_url", |url: String| {
            url.contains("status=active") && url.contains("search=a")
        });

    Ok(())
}

#[laravel::test]
async fn the_products_index_searches_by_name(app: Application) -> laravel::Result<()> {
    create!(Product::factory() { name: "Mechanical Keyboard" }).await?;
    create!(Product::factory() { name: "Office Chair" }).await?;

    app.get("/products?search=keyboard")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("products.total", 1)
        .equals("products.data.0.name", "Mechanical Keyboard")
        .equals("filters.search", "keyboard");

    Ok(())
}

#[laravel::test]
async fn the_products_search_treats_wildcards_literally(app: Application) -> laravel::Result<()> {
    create!(Product::factory() { name: "Office Chair" }).await?;
    create!(Product::factory() { name: "100% Cotton" }).await?;
    create!(Product::factory() { name: "snake_case mug" }).await?;
    let admin = admin().await?;

    app.get("/products?search=%25")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("products.total", 1)
        .equals("products.data.0.name", "100% Cotton");

    app.get("/products?search=_")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("products.total", 1)
        .equals("products.data.0.name", "snake_case mug");

    Ok(())
}

#[laravel::test]
async fn the_create_product_page_renders(app: Application) -> laravel::Result<()> {
    app.get("/products/create")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Create");

    Ok(())
}

#[laravel::test]
async fn a_product_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/products")
        .acting_as(&admin().await?)
        .form(valid_product(&[]))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Products/Index")
        .flash("toast", "Product created.");

    app.assert_database_has(
        "products",
        json!({ "name": "Mechanical Keyboard", "slug": "mechanical-keyboard", "stock": 12, "status": "active" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_product_redirects_to_the_index_once_created(app: Application) -> laravel::Result<()> {
    app.post("/products")
        .acting_as(&admin().await?)
        .form(valid_product(&[]))
        .await
        .assert_redirect_to("/products");

    Ok(())
}

#[laravel::test]
async fn a_product_defaults_to_draft_with_no_stock(app: Application) -> laravel::Result<()> {
    app.post("/products")
        .acting_as(&admin().await?)
        .form(product_without(&["status", "stock", "description"]))
        .await
        .assert_redirect_to("/products");

    app.assert_database_has(
        "products",
        json!({ "slug": "mechanical-keyboard", "stock": 0, "status": "draft", "description": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_product_stored_with_an_empty_status_is_a_draft(app: Application) -> laravel::Result<()> {
    app.post("/products")
        .acting_as(&admin().await?)
        .form(valid_product(&[("status", ""), ("stock", "")]))
        .await
        .assert_redirect_to("/products");

    app.assert_database_has(
        "products",
        json!({ "slug": "mechanical-keyboard", "stock": 0, "status": "draft" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_product_needs_valid_input(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let cases = [
        ("name", ""),
        ("slug", ""),
        ("price", ""),
        ("price", "abc"),
        ("price", "0"),
        ("price", "-5"),
        ("price", "9.999"),
        ("stock", "1.5"),
        ("stock", "-1"),
        ("status", "published"),
    ];

    for (field, value) in cases {
        app.post("/products")
            .acting_as(&admin)
            .from("/products/create")
            .form(valid_product(&[(field, value)]))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("products").await;

    Ok(())
}

#[laravel::test]
async fn a_product_slug_must_be_unique(app: Application) -> laravel::Result<()> {
    create!(Product::factory() { slug: "mechanical-keyboard" }).await?;

    app.post("/products")
        .acting_as(&admin().await?)
        .from("/products/create")
        .form(valid_product(&[]))
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    app.assert_database_count("products", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_product_can_be_shown(app: Application) -> laravel::Result<()> {
    let price: Decimal = "12.50".parse()?;
    let product = create!(Product::factory() { name: "Desk Lamp", price }).await?;

    app.get(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Show")
        .equals("product.name", "Desk Lamp")
        .equals("product.price", "12.50")
        .equals("can.update", true)
        .equals("can.delete", true);

    Ok(())
}

#[laravel::test]
async fn a_missing_product_is_not_found(app: Application) -> laravel::Result<()> {
    app.get("/products/999999")
        .acting_as(&admin().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_edit_product_page_renders(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Edit")
        .equals("product.id", product.id);

    Ok(())
}

#[laravel::test]
async fn a_product_can_be_updated(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    app.put(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .form(valid_product(&[]))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Products/Show")
        .flash("toast", "Product updated.");

    let updated = Product::find_or_fail(product.id).await?;
    assert_eq!(updated.name, "Mechanical Keyboard");
    assert_eq!(updated.price.to_string(), "89.90");
    assert_eq!(updated.stock, 12);
    assert_eq!(updated.status, ProductStatus::Active);

    Ok(())
}

#[laravel::test]
async fn a_product_redirects_to_its_page_once_updated(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    app.put(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .form(valid_product(&[]))
        .await
        .assert_redirect_to(format!("/products/{}", product.id));

    Ok(())
}

#[laravel::test]
async fn a_product_can_keep_its_own_slug_on_update(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory() { slug: "mechanical-keyboard" }).await?;
    let path = format!("/products/{}", product.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_product(&[]))
        .await
        .assert_redirect_to(&path);

    Ok(())
}

#[laravel::test]
async fn a_product_cannot_take_another_products_slug(app: Application) -> laravel::Result<()> {
    create!(Product::factory() { slug: "mechanical-keyboard" }).await?;
    let product = Product::factory().create().await?;
    let path = format!("/products/{}", product.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_product(&[]))
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn a_product_update_needs_valid_input(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let path = format!("/products/{}", product.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_product(&[("price", "0")]))
        .await
        .assert_redirect_back_with_errors(&["price"]);

    Ok(())
}

#[laravel::test]
async fn a_product_can_be_deleted(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    app.delete(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Products/Index")
        .flash("toast", "Product deleted.");

    app.assert_model_missing(&product).await;

    Ok(())
}

#[laravel::test]
async fn a_product_shows_the_posts_that_feature_it(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    create!(Post::factory() { title: "Unrelated" }).await?;
    create!(Post::factory() { title: "Keyboard Roundup" })
        .has(Post::products, (&product, in_order(0)))
        .await?;

    app.get(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Products/Show")
        .has_count("product.posts", 1)
        .equals("product.posts.0.title", "Keyboard Roundup");

    Ok(())
}

#[laravel::test]
async fn the_products_index_counts_only_open_tasks(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    Task::factory().for_(Task::taskable, &product).count(2).create().await?;
    Task::factory().for_(Task::taskable, &product).done().create().await?;
    Task::factory().in_progress().create().await?;

    app.get("/products")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("products.data.0.open_tasks_count", 2);

    Ok(())
}

#[laravel::test]
async fn a_product_page_lists_its_tasks_in_order_with_their_assignees(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let assignee = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let first = Task::factory()
        .for_(Task::taskable, &product)
        .for_(Task::assignee, &assignee)
        .create()
        .await?;
    let second = Task::factory().for_(Task::taskable, &product).create().await?;
    Task::factory().create().await?;

    app.get(format!("/products/{}", product.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Products/Show")
        .has_count("product.tasks", 2)
        .equals("product.tasks.0.id", first.id)
        .equals("product.tasks.0.taskable_type", "product")
        .equals("product.tasks.0.taskable_id", product.id)
        .equals("product.tasks.0.assignee.name", "Ada Lovelace")
        .equals("product.tasks.1.id", second.id);

    Ok(())
}
