use app::models::{Featured, Post, Product, ProductStatus, Task, TaskStatus, Taskable, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_database_seeder_creates_the_demo_accounts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_count("users", 5).await;

    let admin = User::first_where(User::email.eq("admin@example.com"))
        .await?
        .expect("the demo admin");
    assert!(admin.is_admin);

    let admins = User::query().filter(User::is_admin.eq(true)).count().await?;
    assert_eq!(admins, 1);

    Ok(())
}

#[laravel::test]
async fn the_database_seeder_creates_the_demo_products(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_count("products", 20).await;

    for (status, expected) in [
        (ProductStatus::Active, 14),
        (ProductStatus::Draft, 4),
        (ProductStatus::Archived, 2),
    ] {
        let found = Product::query().filter(Product::status.eq(status)).count().await?;
        assert_eq!(found, expected);
    }

    Ok(())
}

#[laravel::test]
async fn the_database_seeder_creates_the_demo_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_count("posts", 8).await;

    let now = laravel::now().timestamp();
    let published = Post::query()
        .filter(Post::published_at.is_not_null() & Post::published_at.le(now))
        .count()
        .await?;
    let scheduled = Post::query().filter(Post::published_at.gt(now)).count().await?;
    let drafts = Post::query().filter(Post::published_at.is_null()).count().await?;
    assert_eq!((published, scheduled, drafts), (4, 2, 2));

    let posts = Post::query()
        .with(Post::products.query(|p| p.order_by(Featured::position)))
        .get()
        .await?;
    for post in &posts {
        let positions: Vec<i64> = post.products.iter().map(|product| product.join.position).collect();
        let expected: Vec<i64> = (1..=positions.len() as i64).collect();

        assert!(
            (2..=5).contains(&positions.len()),
            "post {} features {positions:?}",
            post.id
        );
        assert_eq!(positions, expected, "post {} positions", post.id);
        assert_eq!(post.products[0].join.note.as_deref(), Some("Our top pick"));
    }

    Ok(())
}

#[laravel::test]
async fn the_database_seeder_creates_the_demo_tasks(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_count("tasks", 25).await;

    // Loading the non-optional `taskable` fails if any task points at a missing row.
    let tasks = Task::query().with((Task::assignee, Task::taskable)).get().await?;

    for task in &tasks {
        let completed = task.completed_at.is_some();
        assert_eq!(
            task.status == TaskStatus::Done,
            completed,
            "task {}: {:?} with completed_at {:?}",
            task.id,
            task.status,
            task.completed_at
        );
    }

    let count = |status| tasks.iter().filter(|task| task.status == status).count();
    assert_eq!(
        (
            count(TaskStatus::Pending),
            count(TaskStatus::InProgress),
            count(TaskStatus::Done)
        ),
        (14, 5, 6)
    );

    let today = laravel::time::today();
    let overdue = tasks
        .iter()
        .filter(|task| task.status != TaskStatus::Done && task.due_date.is_some_and(|due| due < today))
        .count();
    assert_eq!(overdue, 5);

    let unassigned = tasks.iter().filter(|task| task.user_id.is_none()).count();
    assert_eq!(unassigned, 7);

    let on_posts = tasks
        .iter()
        .filter(|task| matches!(&*task.taskable, Taskable::Post(_)))
        .count();
    assert_eq!((on_posts, tasks.len() - on_posts), (11, 14));

    Ok(())
}
