use laravel::model::{MorphType, create};
use laravel::time::ToSpan;

use crate::models::{Post, Product, Task, TaskPriority, TaskStatus, User};

use TaskPriority::{High, Low, Medium};
use TaskStatus::{Done, InProgress, Pending};

/// What a seeded task is about: an index into the seeded products or posts.
enum On {
    Product(usize),
    Post(usize),
}

type Entry = (On, &'static str, TaskStatus, TaskPriority, Option<usize>, i32);

pub async fn tasks() -> laravel::Result<()> {
    let assignees = User::query().order_by(User::id).get().await?;
    let catalog = Product::query().order_by(Product::id).get().await?;
    let articles = Post::query().order_by(Post::id).get().await?;

    let today = laravel::time::today();

    // Taskable, title, status and priority, the index of the assignee into the seeded users (if
    // any), and the due date in days from today (negative is overdue, 0 is none).
    let entries: [Entry; 25] = [
        (On::Product(5), "Restock webcams", Pending, High, Some(1), -3),
        (On::Product(10), "Restock portable SSDs", InProgress, High, Some(2), -1),
        (On::Product(0), "Update product photos", Pending, Medium, Some(3), 7),
        (On::Product(1), "Review monitor pricing", Done, Medium, Some(0), 0),
        (On::Product(2), "Write product description", Done, Low, Some(4), 0),
        (
            On::Product(3),
            "Check standing desk assembly guide",
            InProgress,
            Medium,
            Some(1),
            10,
        ),
        (
            On::Product(14),
            "Finalize microphone specs",
            Pending,
            Medium,
            Some(2),
            14,
        ),
        (On::Product(15), "Photograph monitor arm", Pending, Low, None, 0),
        (
            On::Product(17),
            "Confirm graphics tablet supplier",
            Pending,
            High,
            Some(0),
            -5,
        ),
        (
            On::Product(18),
            "Remove projector from the catalog",
            Done,
            Low,
            Some(3),
            0,
        ),
        (On::Product(19), "Archive earbuds listing", Done, Low, None, 0),
        (On::Product(6), "Compare dock port layouts", Pending, Medium, None, 21),
        (
            On::Product(11),
            "Test chair lumbar support",
            InProgress,
            Low,
            Some(4),
            5,
        ),
        (
            On::Product(12),
            "Update speaker battery claims",
            Pending,
            Medium,
            None,
            0,
        ),
        (On::Post(0), "Proofread", InProgress, High, Some(1), 2),
        (On::Post(0), "Add SEO metadata", Pending, Medium, Some(2), 4),
        (On::Post(1), "Proofread", Done, Medium, Some(3), 0),
        (On::Post(1), "Fact-check prices", Done, High, Some(0), 0),
        (On::Post(2), "Add comparison table", Pending, Medium, Some(4), -2),
        (On::Post(2), "Pick hero image", Pending, Low, None, 0),
        (On::Post(3), "Add SEO metadata", Pending, Low, None, 12),
        (On::Post(4), "Finish first draft", InProgress, High, Some(3), -4),
        (On::Post(5), "Record audio samples", Pending, Medium, Some(4), 9),
        (On::Post(6), "Schedule social posts", Pending, High, Some(1), 3),
        (On::Post(7), "Proofread", Pending, Medium, None, 6),
    ];

    for (on, title, status, priority, assignee, due_in) in entries {
        let user_id = assignee.map(|index| assignees[index].id);
        let due_date = (due_in != 0).then(|| today.saturating_add(due_in.days()));

        let (taskable_type, taskable_id) = match on {
            On::Product(index) => (MorphType::of::<Product>(), catalog[index].id),
            On::Post(index) => (MorphType::of::<Post>(), articles[index].id),
        };

        create!(Task {
            taskable_type,
            taskable_id,
            user_id,
            title,
            status,
            priority,
            due_date,
        })
        .await?;
    }

    Ok(())
}
