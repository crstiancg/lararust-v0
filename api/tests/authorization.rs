mod common;

use app::models::{Post, Product, Task, User};
use common::{valid_post, valid_product, valid_task};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn non_admins_can_browse_products(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.get("/products")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Index");

    app.get(format!("/products/{}", product.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Show");

    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_manage_products(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let path = format!("/products/{}", product.id);

    app.get("/products/create").acting_as(&member).await.assert_forbidden();
    app.post("/products")
        .acting_as(&member)
        .form(valid_product(&[]))
        .await
        .assert_forbidden();

    app.get(format!("{path}/edit"))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.put(&path)
        .acting_as(&member)
        .form(valid_product(&[]))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&member).await.assert_forbidden();

    app.assert_database_count("products", 1).await;
    app.assert_database_has(
        "products",
        serde_json::json!({ "id": product.id, "name": product.name }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_products(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = Product::factory().create().await?;
    let path = format!("/products/{}", product.id);

    app.get("/products/create").acting_as(&admin).await.assert_ok();
    app.get(format!("{path}/edit")).acting_as(&admin).await.assert_ok();

    app.post("/products")
        .acting_as(&admin)
        .form(valid_product(&[("slug", "a-new-product")]))
        .await
        .assert_redirect_to("/products");
    app.put(&path)
        .acting_as(&admin)
        .form(valid_product(&[]))
        .await
        .assert_redirect_to(&path);
    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/products");

    Ok(())
}

#[laravel::test]
async fn product_abilities_are_shared_with_the_pages(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let product = Product::factory().create().await?;
    let path = format!("/products/{}", product.id);

    app.get("/products")
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("can_create", false)
        .equals("products.data.0.can.update", false)
        .equals("products.data.0.can.delete", false);

    app.get(&path)
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("can.update", false)
        .equals("can.delete", false);

    app.get("/products")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can_create", true)
        .equals("products.data.0.can.update", true)
        .equals("products.data.0.can.delete", true);

    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can.update", true)
        .equals("can.delete", true);

    Ok(())
}

#[laravel::test]
async fn any_user_can_start_a_post_and_their_author_is_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/posts/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Create")
        .missing("users");

    app.post("/posts")
        .acting_as(&user)
        .form(valid_post(&[]))
        .await
        .assert_redirect_to("/posts");

    app.assert_database_has("posts", json!({ "slug": "keyboard-roundup", "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_post_author_is_always_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let other_id = other.id.to_string();

    app.post("/posts")
        .acting_as(&user)
        .form(valid_post(&[("user_id", other_id.as_str())]))
        .await
        .assert_redirect_to("/posts");

    app.assert_database_has("posts", json!({ "slug": "keyboard-roundup", "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn updating_a_post_never_changes_its_author(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let other_id = other.id.to_string();
    let post = Post::factory().for_(Post::author, &user).create().await?;
    let path = format!("/posts/{}", post.id);

    app.put(&path)
        .acting_as(&user)
        .form(valid_post(&[("user_id", other_id.as_str())]))
        .await
        .assert_redirect_to(&path);

    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "title": "Keyboard Roundup", "user_id": user.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_admin_editing_a_post_keeps_its_author(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let post = Post::factory().create().await?;

    app.put(format!("/posts/{}", post.id))
        .acting_as(&admin)
        .form(valid_post(&[]))
        .await
        .assert_redirect_to(format!("/posts/{}", post.id));

    app.assert_database_has("posts", json!({ "id": post.id, "user_id": post.user_id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn only_the_author_or_an_admin_may_change_a_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    for (user, allowed) in [(&author, true), (&other, false), (&admin, true)] {
        let post = Post::factory().for_(Post::author, &author).create().await?;
        let path = format!("/posts/{}", post.id);

        let edit = app.get(format!("{path}/edit")).acting_as(user).await;
        let update = app.put(&path).acting_as(user).form(valid_post(&[])).await;
        let destroy = app.delete(&path).acting_as(user).await;

        if allowed {
            edit.assert_ok();
            update.assert_redirect_to(&path);
            destroy.assert_redirect_to("/posts");
            app.assert_model_missing(&post).await;
        } else {
            edit.assert_forbidden();
            update.assert_forbidden();
            destroy.assert_forbidden();
            app.assert_database_has("posts", json!({ "id": post.id, "title": post.title }))
                .await;
        }
    }

    Ok(())
}

#[laravel::test]
async fn any_user_can_view_any_post(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.get("/posts")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Index");

    app.get(format!("/posts/{}", post.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Posts/Show");

    Ok(())
}

#[laravel::test]
async fn post_abilities_are_shared_with_the_pages(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let post = Post::factory().for_(Post::author, &author).create().await?;
    let path = format!("/posts/{}", post.id);

    for (user, can) in [(&author, true), (&other, false), (&admin, true)] {
        app.get("/posts")
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("can_create", true)
            .equals("posts.data.0.can.update", can)
            .equals("posts.data.0.can.delete", can);

        app.get(&path)
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("can.update", can)
            .equals("can.delete", can);
    }

    Ok(())
}

#[laravel::test]
async fn any_user_can_manage_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let task = Task::factory().create().await?;
    let path = format!("/tasks/{}", task.id);

    app.get("/tasks/create").acting_as(&user).await.assert_ok();
    app.post("/tasks")
        .acting_as(&user)
        .form(valid_task("post", post.id, &[]))
        .await
        .assert_redirect_to("/tasks");
    app.get(format!("{path}/edit")).acting_as(&user).await.assert_ok();
    app.put(&path)
        .acting_as(&user)
        .form(valid_task("post", post.id, &[]))
        .await
        .assert_redirect_to(&path);
    app.delete(&path).acting_as(&user).await.assert_redirect_to("/tasks");

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_can_show_only_my_tasks(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let someone = User::factory().create().await?;
    let mine = Task::factory().for_(Task::assignee, &me).count(2).create().await?;
    Task::factory().for_(Task::assignee, &someone).create().await?;
    Task::factory().create().await?;

    app.get("/tasks")
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("tasks.total", 4)
        .equals("filters.mine", false);

    app.get("/tasks?mine=1")
        .acting_as(&me)
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.total", 2)
        .equals("filters.mine", true)
        .equals("tasks.data.0.user_id", me.id)
        .equals("tasks.data.1.id", mine[0].id);

    Ok(())
}

#[laravel::test]
async fn my_tasks_combines_with_the_other_filters(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    Task::factory().for_(Task::assignee, &me).done().create().await?;
    Task::factory().for_(Task::assignee, &me).create().await?;
    Task::factory().done().create().await?;

    app.get("/tasks?mine=1&status=done")
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("tasks.total", 1);

    Ok(())
}

#[laravel::test]
async fn my_tasks_stays_applied_in_the_page_links(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    Task::factory().for_(Task::assignee, &me).count(12).create().await?;
    Task::factory().count(3).create().await?;

    app.get("/tasks?mine=1")
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("tasks.total", 12)
        .satisfies("tasks.next_page_url", |url: String| url.contains("mine="));

    Ok(())
}
