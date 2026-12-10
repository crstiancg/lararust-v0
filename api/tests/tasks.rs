mod common;

use app::models::{Post, Product, Task, TaskPriority, TaskStatus, User};
use common::valid_task;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn member() -> laravel::Result<User> {
    User::factory().create().await
}

async fn sole_task() -> laravel::Result<Task> {
    Ok(Task::query().get().await?.pop().expect("a task"))
}

#[laravel::test]
async fn the_tasks_index_lists_tasks_with_assignee_and_taskable(app: Application) -> laravel::Result<()> {
    let assignee = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let product = create!(Product::factory() { name: "Mechanical Keyboard" }).await?;
    let post = create!(Post::factory() { title: "Keyboard Roundup" }).await?;
    Task::factory()
        .for_(Task::taskable, &product)
        .for_(Task::assignee, &assignee)
        .create()
        .await?;
    Task::factory().for_(Task::taskable, &post).create().await?;

    app.get("/tasks")
        .acting_as(&member().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.total", 2)
        .equals("tasks.data.1.assignee.name", "Ada Lovelace")
        .equals("tasks.data.1.taskable_type", "product")
        .equals("tasks.data.1.taskable.name", "Mechanical Keyboard")
        .equals("tasks.data.0.taskable_type", "post")
        .equals("tasks.data.0.taskable.title", "Keyboard Roundup");

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_is_paginated(app: Application) -> laravel::Result<()> {
    Task::factory().count(12).create().await?;

    app.get("/tasks")
        .acting_as(&member().await?)
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.per_page", 10)
        .equals("tasks.total", 12)
        .equals("tasks.last_page", 2)
        .has_count("tasks.data", 10);

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_filters_by_status_priority_and_type(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    Task::factory().done().create().await?;
    Task::factory().high_priority().create().await?;
    Task::factory()
        .for_(Task::taskable, &product)
        .in_progress()
        .create()
        .await?;
    let user = member().await?;

    for (query, total) in [
        ("status=done", 1),
        ("priority=high", 1),
        ("type=product", 1),
        ("type=post", 2),
        ("status=in_progress&type=product", 1),
        ("status=done&type=product", 0),
    ] {
        app.get(format!("/tasks?{query}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("tasks.total", total);
    }

    app.get("/tasks?status=done")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.status", "done");
    app.get("/tasks?type=product")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.type", "product");

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_ignores_unknown_filter_values(app: Application) -> laravel::Result<()> {
    Task::factory().count(2).create().await?;

    app.get("/tasks?status=bogus&priority=bogus&type=bogus")
        .acting_as(&member().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tasks.total", 2)
        .equals("filters.status", json!(null))
        .equals("filters.priority", json!(null))
        .equals("filters.type", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_searches_by_title_treating_wildcards_literally(app: Application) -> laravel::Result<()> {
    create!(Task::factory() { title: "Review copy" }).await?;
    create!(Task::factory() { title: "100% done" }).await?;
    create!(Task::factory() { title: "snake_case" }).await?;
    let user = member().await?;

    app.get("/tasks?search=REVIEW")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.total", 1)
        .equals("tasks.data.0.title", "Review copy");
    app.get("/tasks?search=%25")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.total", 1)
        .equals("tasks.data.0.title", "100% done");
    app.get("/tasks?search=_")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.total", 1)
        .equals("tasks.data.0.title", "snake_case");

    Ok(())
}

#[laravel::test]
async fn the_tasks_index_keeps_the_filters_in_the_page_links(app: Application) -> laravel::Result<()> {
    Task::factory().done().count(12).create().await?;

    app.get("/tasks?status=done&search=a")
        .acting_as(&member().await?)
        .await
        .assert_inertia()
        .satisfies("tasks.next_page_url", |url: String| {
            url.contains("status=done") && url.contains("search=a")
        });

    Ok(())
}

#[laravel::test]
async fn the_create_task_page_receives_options_and_prefill(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "0 First Alphabetically" }).await?;
    let post = Post::factory().for_(Post::author, &user).create().await?;
    let product = Product::factory().create().await?;

    app.get(format!(
        "/tasks/create?taskable_type=product&taskable_id={}",
        product.id
    ))
    .acting_as(&user)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Tasks/Create")
    .equals("users.0.id", user.id)
    .equals("posts.0.id", post.id)
    .equals("posts.0.title", post.title.as_str())
    .equals("products.0.id", product.id)
    .equals("products.0.name", product.name.as_str())
    .equals("prefill.taskable_type", "product")
    .equals("prefill.taskable_id", product.id);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_created_on_a_post_and_a_product(app: Application) -> laravel::Result<()> {
    let user = member().await?;
    let post = Post::factory().create().await?;
    let product = Product::factory().create().await?;
    let assignee = member().await?;
    let assignee_id = assignee.id.to_string();

    app.post("/tasks")
        .acting_as(&user)
        .form(valid_task(
            "post",
            post.id,
            &[
                ("user_id", assignee_id.as_str()),
                ("description", "Check the intro"),
                ("priority", "high"),
                ("due_date", "2026-02-01"),
            ],
        ))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .flash("toast", "Task created.");
    app.post("/tasks")
        .acting_as(&user)
        .form(valid_task("product", product.id, &[]))
        .await
        .assert_redirect_to("/tasks");

    app.assert_database_has(
        "tasks",
        json!({
            "taskable_type": "post", "taskable_id": post.id, "user_id": assignee.id,
            "title": "Review copy", "description": "Check the intro", "priority": "high",
            "status": "pending", "due_date": "2026-02-01",
        }),
    )
    .await;
    app.assert_database_has(
        "tasks",
        json!({
            "taskable_type": "product", "taskable_id": product.id, "user_id": null,
            "priority": "medium", "status": "pending", "due_date": null, "completed_at": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_task_created_as_done_gets_a_completion_time(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.post("/tasks")
        .acting_as(&member().await?)
        .form(valid_task("post", post.id, &[("status", "done")]))
        .await
        .assert_redirect_to("/tasks");

    assert!(sole_task().await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_task_needs_valid_input(app: Application) -> laravel::Result<()> {
    let user = member().await?;
    let long_title = "t".repeat(256);

    let cases = [
        ("title", ""),
        ("title", long_title.as_str()),
        ("status", "blocked"),
        ("priority", "urgent"),
        ("due_date", "tomorrow"),
        ("user_id", "999999"),
        ("taskable_type", ""),
        ("taskable_type", "user"),
        ("taskable_id", ""),
        ("taskable_id", "999999"),
    ];

    for (field, value) in cases {
        let post = Post::factory().create().await?;

        app.post("/tasks")
            .acting_as(&user)
            .from("/tasks/create")
            .form(valid_task("post", post.id, &[(field, value)]))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn a_task_must_point_at_an_existing_row_of_its_own_type(app: Application) -> laravel::Result<()> {
    let user = member().await?;
    let post = Post::factory().create().await?;
    // Products and posts count their ids separately, so only a post with this id exists.
    let missing_product = post.id + 1000;

    for id in [missing_product, post.id + 1000] {
        app.post("/tasks")
            .acting_as(&user)
            .from("/tasks/create")
            .form(valid_task("product", id, &[]))
            .await
            .assert_redirect_back_with_errors(&["taskable_id"]);
    }

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_shown_with_its_taskable_and_assignee(app: Application) -> laravel::Result<()> {
    let assignee = create!(User::factory() { name: "Ada Lovelace" }).await?;
    let product = create!(Product::factory() { name: "Mechanical Keyboard" }).await?;
    let task = Task::factory()
        .for_(Task::taskable, &product)
        .for_(Task::assignee, &assignee)
        .create()
        .await?;

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&member().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Show")
        .equals("task.title", task.title.as_str())
        .equals("task.assignee.name", "Ada Lovelace")
        .equals("task.taskable_type", "product")
        .equals("task.taskable.name", "Mechanical Keyboard");

    Ok(())
}

#[laravel::test]
async fn a_missing_task_is_not_found(app: Application) -> laravel::Result<()> {
    app.get("/tasks/999999")
        .acting_as(&member().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_edit_task_page_renders_with_the_form_data(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&member().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Edit")
        .equals("task.id", task.id)
        .equals("posts.0.id", task.taskable_id);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_updated_and_moved_to_another_taskable(app: Application) -> laravel::Result<()> {
    let assignee = member().await?;
    let assignee_id = assignee.id.to_string();
    let product = Product::factory().create().await?;
    let task = Task::factory().create().await?;

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member().await?)
        .form(valid_task(
            "product",
            product.id,
            &[("user_id", assignee_id.as_str()), ("priority", "low")],
        ))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Tasks/Show")
        .flash("toast", "Task updated.");

    app.assert_database_has(
        "tasks",
        json!({
            "id": task.id, "title": "Review copy", "taskable_type": "product",
            "taskable_id": product.id, "user_id": assignee.id, "priority": "low",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_invalid_task_update_changes_nothing(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let path = format!("/tasks/{}", task.id);

    app.put(&path)
        .acting_as(&member().await?)
        .from(&format!("{path}/edit"))
        .form(valid_task("post", task.taskable_id, &[("title", "")]))
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_has("tasks", json!({ "id": task.id, "title": task.title }))
        .await;

    Ok(())
}

#[laravel::test]
async fn marking_a_task_done_sets_completed_at_and_leaving_done_clears_it(app: Application) -> laravel::Result<()> {
    let user = member().await?;
    let task = Task::factory().create().await?;
    let path = format!("/tasks/{}", task.id);
    let taskable_id = task.taskable_id;

    app.put(&path)
        .acting_as(&user)
        .form(valid_task("post", taskable_id, &[("status", "done")]))
        .await
        .assert_redirect_to(&path);

    let done = sole_task().await?;
    assert_eq!(done.status, TaskStatus::Done);
    let completed_at = done.completed_at.expect("completed_at is set");

    app.put(&path)
        .acting_as(&user)
        .form(valid_task(
            "post",
            taskable_id,
            &[("status", "done"), ("title", "Renamed while done")],
        ))
        .await
        .assert_redirect_to(&path);

    let again = sole_task().await?;
    assert_eq!(again.title, "Renamed while done");
    assert_eq!(again.completed_at, Some(completed_at), "completed_at is kept");

    app.put(&path)
        .acting_as(&user)
        .form(valid_task("post", taskable_id, &[("status", "in_progress")]))
        .await
        .assert_redirect_to(&path);

    let reopened = sole_task().await?;
    assert_eq!(reopened.status, TaskStatus::InProgress);
    assert_eq!(reopened.completed_at, None);

    Ok(())
}

#[laravel::test]
async fn a_task_defaults_to_pending_and_medium_priority(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.post("/tasks")
        .acting_as(&member().await?)
        .form(valid_task("post", post.id, &[]))
        .await
        .assert_redirect_to("/tasks");

    let task = sole_task().await?;
    assert_eq!(task.status, TaskStatus::Pending);
    assert_eq!(task.priority, TaskPriority::Medium);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_deleted(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&member().await?)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .flash("toast", "Task deleted.");

    app.assert_model_missing(&task).await;
    app.assert_database_count("posts", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_deletes_only_its_tasks(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    // A product that shares the post's id must keep its tasks.
    let product = Product::factory().create().await?;
    Task::factory().for_(Task::taskable, &post).count(2).create().await?;
    Task::factory().for_(Task::taskable, &product).create().await?;
    let other = Task::factory().create().await?;

    post.delete().await?;

    app.assert_database_count("tasks", 2).await;
    app.assert_database_has("tasks", json!({ "id": other.id })).await;
    app.assert_database_has(
        "tasks",
        json!({ "taskable_type": "product", "taskable_id": product.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_product_deletes_only_its_tasks(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    Task::factory().for_(Task::taskable, &product).count(2).create().await?;
    let other = Task::factory().create().await?;

    product.delete().await?;

    app.assert_database_count("tasks", 1).await;
    app.assert_database_has("tasks", json!({ "id": other.id })).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_assignee_unassigns_their_tasks(app: Application) -> laravel::Result<()> {
    let user = member().await?;
    Task::factory().for_(Task::assignee, &user).count(2).create().await?;

    user.delete().await?;

    app.assert_database_count("tasks", 2).await;
    app.assert_database_has("tasks", json!({ "user_id": null })).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_their_posts_and_those_tasks_too(app: Application) -> laravel::Result<()> {
    let author = member().await?;
    let post = Post::factory().for_(Post::author, &author).create().await?;
    let product = Product::factory().create().await?;
    let other_post = Post::factory().create().await?;
    Task::factory().for_(Task::taskable, &post).create().await?;
    let survivor = Task::factory().for_(Task::taskable, &product).create().await?;
    let assigned = Task::factory()
        .for_(Task::taskable, &other_post)
        .for_(Task::assignee, &author)
        .create()
        .await?;

    author.delete().await?;

    app.assert_model_missing(&post).await;
    app.assert_database_count("tasks", 2).await;
    app.assert_database_has("tasks", json!({ "id": survivor.id })).await;
    app.assert_database_has("tasks", json!({ "id": assigned.id, "user_id": null }))
        .await;

    Ok(())
}
