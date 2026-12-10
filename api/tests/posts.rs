mod common;

use app::models::{Featured, Post, Product, Task, User};
use common::{featuring, in_order, valid_post};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

#[laravel::test]
async fn the_posts_index_lists_posts_with_author_and_product_count(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let products = Product::factory().count(2).create().await?;
    Post::factory()
        .for_(Post::author, &author)
        .has(Post::products, (&products, in_order))
        .create()
        .await?;

    app.get("/posts")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Index")
        .equals("posts.total", 1)
        .equals("posts.data.0.author.name", "Ada Lovelace")
        .equals("posts.data.0.products_count", 2);

    Ok(())
}

#[laravel::test]
async fn the_posts_index_is_paginated(app: Application) -> laravel::Result<()> {
    Post::factory().count(12).create().await?;

    app.get("/posts")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Index")
        .equals("posts.per_page", 10)
        .equals("posts.total", 12)
        .equals("posts.last_page", 2)
        .has_count("posts.data", 10);

    Ok(())
}

#[laravel::test]
async fn the_posts_index_orders_the_newest_first(app: Application) -> laravel::Result<()> {
    let first = Post::factory().create().await?;
    let second = Post::factory().create().await?;

    app.get("/posts")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("posts.data.0.id", second.id)
        .equals("posts.data.1.id", first.id);

    Ok(())
}

#[laravel::test]
async fn the_posts_index_filters_by_published_status(app: Application) -> laravel::Result<()> {
    Post::factory().published().count(2).create().await?;
    Post::factory().create().await?;
    Post::factory().scheduled().create().await?;

    app.get("/posts?status=published")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Index")
        .equals("posts.total", 2)
        .equals("filters.status", "published");

    Ok(())
}

#[laravel::test]
async fn the_posts_index_filters_by_draft_status(app: Application) -> laravel::Result<()> {
    Post::factory().published().create().await?;
    Post::factory().create().await?;
    Post::factory().scheduled().create().await?;

    app.get("/posts?status=draft")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Index")
        .equals("posts.total", 2);

    Ok(())
}

#[laravel::test]
async fn the_posts_index_ignores_an_unknown_status(app: Application) -> laravel::Result<()> {
    Post::factory().count(2).create().await?;

    app.get("/posts?status=archived")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("posts.total", 2)
        .equals("filters.status", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_posts_index_keeps_the_filters_in_the_page_links(app: Application) -> laravel::Result<()> {
    Post::factory().published().count(12).create().await?;

    app.get("/posts?status=published&search=a")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .satisfies("posts.next_page_url", |url: String| {
            url.contains("status=published") && url.contains("search=a")
        });

    Ok(())
}

#[laravel::test]
async fn the_posts_index_searches_by_title(app: Application) -> laravel::Result<()> {
    create!(Post::factory() { title: "Keyboard Roundup" }).await?;
    create!(Post::factory() { title: "Chair Review" }).await?;

    app.get("/posts?search=keyboard")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("posts.total", 1)
        .equals("posts.data.0.title", "Keyboard Roundup")
        .equals("filters.search", "keyboard");

    Ok(())
}

#[laravel::test]
async fn the_posts_search_treats_wildcards_literally(app: Application) -> laravel::Result<()> {
    create!(Post::factory() { title: "Keyboard Roundup" }).await?;
    create!(Post::factory() { title: "100% Wool" }).await?;
    create!(Post::factory() { title: "snake_case tips" }).await?;
    let admin = admin().await?;

    app.get("/posts?search=%25")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("posts.total", 1)
        .equals("posts.data.0.title", "100% Wool");

    app.get("/posts?search=_")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("posts.total", 1)
        .equals("posts.data.0.title", "snake_case tips");

    Ok(())
}

#[laravel::test]
async fn the_create_post_page_receives_the_products(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    app.get("/posts/create")
        .acting_as(&User::factory().create().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Create")
        .equals("products.0.id", product.id)
        .missing("users");

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_created_with_featured_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let products = Product::factory().count(2).create().await?;
    let form = valid_post(&[("published_at", "2026-01-15T10:30")]);
    let form = featuring(form, products[0].id, "2", "Best overall");
    let form = featuring(form, products[1].id, "1", "");

    app.post("/posts")
        .acting_as(&user)
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Posts/Index")
        .flash("toast", "Post created.");

    app.assert_database_has(
        "posts",
        json!({
            "user_id": user.id,
            "title": "Keyboard Roundup",
            "slug": "keyboard-roundup",
            "published_at": "2026-01-15 10:30:00.000000",
        }),
    )
    .await;

    let post = Post::first_where(Post::slug.eq("keyboard-roundup"))
        .await?
        .expect("the new post");

    app.assert_database_count("post_product", 2).await;
    app.assert_database_has(
        "post_product",
        json!({ "post_id": post.id, "product_id": products[0].id, "position": 2, "note": "Best overall" }),
    )
    .await;
    app.assert_database_has(
        "post_product",
        json!({ "post_id": post.id, "product_id": products[1].id, "position": 1, "note": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_post_redirects_to_the_index_once_created(app: Application) -> laravel::Result<()> {
    app.post("/posts")
        .acting_as(&User::factory().create().await?)
        .form(valid_post(&[]))
        .await
        .assert_redirect_to("/posts");

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_created_without_products_or_a_publish_date(app: Application) -> laravel::Result<()> {
    app.post("/posts")
        .acting_as(&User::factory().create().await?)
        .form(valid_post(&[("published_at", "")]))
        .await
        .assert_redirect_to("/posts");

    app.assert_database_has("posts", json!({ "slug": "keyboard-roundup", "published_at": null }))
        .await;
    app.assert_database_empty("post_product").await;

    Ok(())
}

#[laravel::test]
async fn a_post_needs_valid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let cases = [("title", ""), ("slug", ""), ("body", ""), ("published_at", "tomorrow")];

    for (field, value) in cases {
        app.post("/posts")
            .acting_as(&user)
            .from("/posts/create")
            .form(valid_post(&[(field, value)]))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn a_posts_featured_products_need_valid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let id = product.id.to_string();
    let long_note = "n".repeat(256);

    let cases = [
        ("", "1", "", "products.0.product_id"),
        ("999999", "1", "", "products.0.product_id"),
        (id.as_str(), "", "", "products.0.position"),
        (id.as_str(), "0", "", "products.0.position"),
        (id.as_str(), "1.5", "", "products.0.position"),
        (id.as_str(), "1", long_note.as_str(), "products.0.note"),
    ];

    for (product_id, position, note, field) in cases {
        app.post("/posts")
            .acting_as(&user)
            .from("/posts/create")
            .form(featuring(valid_post(&[]), product_id, position, note))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("posts").await;
    app.assert_database_empty("post_product").await;

    Ok(())
}

#[laravel::test]
async fn a_post_cannot_feature_the_same_product_twice(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let form = featuring(valid_post(&[]), product.id, "1", "");
    let form = featuring(form, product.id, "2", "");

    app.post("/posts")
        .acting_as(&User::factory().create().await?)
        .from("/posts/create")
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["products"]);

    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn a_post_slug_must_be_unique(app: Application) -> laravel::Result<()> {
    create!(Post::factory() { slug: "keyboard-roundup" }).await?;

    app.post("/posts")
        .acting_as(&User::factory().create().await?)
        .from("/posts/create")
        .form(valid_post(&[]))
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    app.assert_database_count("posts", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_shown_with_its_products_in_position_order(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let products = Product::factory().count(2).create().await?;
    let post = Post::factory()
        .for_(Post::author, &author)
        .has(
            Post::products,
            (&products, |index: usize| {
                joined!(Featured {
                    position: 2 - index as i64,
                    note: ["Second", "First"][index]
                })
            }),
        )
        .create()
        .await?;

    app.get(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Show")
        .equals("post.author.name", "Ada Lovelace")
        .equals("post.products.0.id", products[1].id)
        .equals("post.products.0.join.position", 1)
        .equals("post.products.0.join.note", "First")
        .equals("post.products.1.id", products[0].id)
        .equals("can.update", true);

    Ok(())
}

#[laravel::test]
async fn a_missing_post_is_not_found(app: Application) -> laravel::Result<()> {
    app.get("/posts/999999")
        .acting_as(&admin().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_edit_post_page_renders_with_the_form_data(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let post = Post::factory()
        .has(Post::products, (&product, in_order))
        .create()
        .await?;

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Edit")
        .equals("post.id", post.id)
        .equals("post.products.0.id", product.id)
        .equals("products.0.id", product.id)
        .missing("users");

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_updated_and_its_products_synced(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let [kept, removed, added] = Product::factory()
        .count(3)
        .create()
        .await?
        .try_into()
        .expect("three products");
    let post = Post::factory()
        .for_(Post::author, &author)
        .has(
            Post::products,
            ([&kept, &removed], |index: usize| {
                joined!(Featured {
                    position: index as i64 + 1,
                    note: ["Old note", "Unused"][index]
                })
            }),
        )
        .create()
        .await?;

    let form = valid_post(&[("published_at", "2026-02-01T08:00")]);
    let form = featuring(form, kept.id, "3", "New note");
    let form = featuring(form, added.id, "1", "");

    app.put(format!("/posts/{}", post.id))
        .acting_as(&author)
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Posts/Show")
        .flash("toast", "Post updated.");

    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "title": "Keyboard Roundup", "published_at": "2026-02-01 08:00:00.000000" }),
    )
    .await;
    app.assert_database_count("post_product", 2).await;
    app.assert_database_has(
        "post_product",
        json!({ "post_id": post.id, "product_id": kept.id, "position": 3, "note": "New note" }),
    )
    .await;
    app.assert_database_has(
        "post_product",
        json!({ "post_id": post.id, "product_id": added.id, "position": 1, "note": null }),
    )
    .await;
    app.assert_database_missing("post_product", json!({ "post_id": post.id, "product_id": removed.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_post_redirects_to_its_page_once_updated(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.put(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .form(valid_post(&[]))
        .await
        .assert_redirect_to(format!("/posts/{}", post.id));

    Ok(())
}

#[laravel::test]
async fn updating_a_post_without_products_detaches_them_all(app: Application) -> laravel::Result<()> {
    let products = Product::factory().count(2).create().await?;
    let post = Post::factory()
        .has(Post::products, (&products, in_order))
        .create()
        .await?;

    app.put(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .form(valid_post(&[]))
        .await
        .assert_redirect_to(format!("/posts/{}", post.id));

    app.assert_database_empty("post_product").await;
    app.assert_database_count("products", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_post_can_keep_its_own_slug_on_update(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { slug: "keyboard-roundup" }).await?;
    let path = format!("/posts/{}", post.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_post(&[]))
        .await
        .assert_redirect_to(&path);

    Ok(())
}

#[laravel::test]
async fn a_post_cannot_take_another_posts_slug(app: Application) -> laravel::Result<()> {
    create!(Post::factory() { slug: "keyboard-roundup" }).await?;
    let post = Post::factory().create().await?;
    let path = format!("/posts/{}", post.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_post(&[]))
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn an_invalid_post_update_leaves_the_products_untouched(app: Application) -> laravel::Result<()> {
    let products = Product::factory().count(2).create().await?;
    let post = Post::factory()
        .has(Post::products, (&products, in_order))
        .create()
        .await?;
    let path = format!("/posts/{}", post.id);

    app.put(&path)
        .acting_as(&admin().await?)
        .from(&format!("{path}/edit"))
        .form(valid_post(&[("title", "")]))
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_count("post_product", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_deleted_and_its_join_rows_go_with_it(app: Application) -> laravel::Result<()> {
    let products = Product::factory().count(2).create().await?;
    let post = Post::factory()
        .has(Post::products, (&products, in_order))
        .create()
        .await?;

    app.delete(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Posts/Index")
        .flash("toast", "Post deleted.");

    app.assert_model_missing(&post).await;
    app.assert_database_empty("post_product").await;
    app.assert_database_count("products", 2).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    Post::factory().for_(Post::author, &author).count(2).create().await?;

    author.delete().await?;

    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn clearing_the_publish_date_turns_a_post_back_into_a_draft(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;

    app.put(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .form(valid_post(&[("published_at", "")]))
        .await
        .assert_redirect_to(format!("/posts/{}", post.id));

    app.assert_database_has("posts", json!({ "id": post.id, "published_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_posts_index_counts_only_open_tasks(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    Task::factory().for_(Task::taskable, &post).count(2).create().await?;
    Task::factory().for_(Task::taskable, &post).done().create().await?;
    let product = Product::factory().create().await?;
    Task::factory().for_(Task::taskable, &product).create().await?;

    app.get("/posts")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Index")
        .equals("posts.data.0.open_tasks_count", 2);

    Ok(())
}

#[laravel::test]
async fn a_post_page_lists_its_tasks_in_order_with_their_assignees(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let assignee = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let first = Task::factory()
        .for_(Task::taskable, &post)
        .for_(Task::assignee, &assignee)
        .create()
        .await?;
    let second = Task::factory().for_(Task::taskable, &post).create().await?;
    Task::factory().create().await?;

    app.get(format!("/posts/{}", post.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Show")
        .has_count("post.tasks", 2)
        .equals("post.tasks.0.id", first.id)
        .equals("post.tasks.0.taskable_type", "post")
        .equals("post.tasks.0.taskable_id", post.id)
        .equals("post.tasks.0.assignee.name", "Ada Lovelace")
        .equals("post.tasks.1.id", second.id);

    Ok(())
}

#[laravel::test]
async fn the_edit_post_page_does_not_load_tasks(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    Task::factory().for_(Task::taskable, &post).create().await?;

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Posts/Edit")
        .missing("post.tasks");

    Ok(())
}
