use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{MorphType, create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{Post, Product, Task, TaskPriority, TaskStatus, Taskable, User};

/// The kinds of record a task can be about, as the forms and filters name them.
#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskableKind {
    Post,
    Product,
}

impl TaskableKind {
    fn morph(self) -> MorphType<Taskable> {
        match self {
            Self::Post => MorphType::of::<Post>(),
            Self::Product => MorphType::of::<Product>(),
        }
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    search: String,
    status: Option<TaskStatus>,
    priority: Option<TaskPriority>,
    r#type: Option<TaskableKind>,
    #[default]
    mine: bool,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Prefill {
    taskable_type: Option<TaskableKind>,
    #[default]
    taskable_id: u64,
}

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct SaveTask {
    #[validate(exists(User::id))]
    user_id: Option<u64>,
    #[fill(skip)]
    taskable_type: TaskableKind,
    #[fill(skip)]
    #[validate(required)]
    taskable_id: u64,
    #[validate(required, max_length(255))]
    title: String,
    description: Option<String>,
    #[fill(skip)]
    status: Option<TaskStatus>,
    #[fill(skip)]
    priority: Option<TaskPriority>,
    due_date: Option<Date>,
}

#[derive(db::FromRow, Serialize)]
struct NameOption {
    id: u64,
    name: String,
}

#[derive(db::FromRow, Serialize)]
struct PostOption {
    id: u64,
    title: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = (!filters.search.is_empty()).then(|| Task::title.contains(&filters.search));

    let tasks = Task::query()
        .with((Task::assignee, Task::taskable))
        .filter(filters.status.map(|status| Task::status.eq(status)))
        .filter(filters.priority.map(|priority| Task::priority.eq(priority)))
        .filter(filters.r#type.map(|kind| Task::taskable_type.eq(kind.morph())))
        .filter(filters.mine.then(|| Task::user_id.eq(user.id)))
        .filter(search)
        .order_by(Task::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("Tasks/Index", props! { tasks, filters }))
}

pub async fn create(Query(prefill): Query<Prefill>) -> laravel::Result<Page> {
    let (users, posts, products) = form_options().await?;

    Ok(inertia::render(
        "Tasks/Create",
        props! { users, posts, products, prefill },
    ))
}

pub async fn store(Valid(input): Valid<SaveTask>) -> laravel::Result<Redirect> {
    let (taskable_type, taskable_id) = taskable_of(&input).await?;

    create!(Task {
        taskable_type,
        taskable_id,
        status: input.status.unwrap_or(TaskStatus::Pending),
        priority: input.priority.unwrap_or(TaskPriority::Medium),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Task created.")?;

    Ok(redirect!(index))
}

pub async fn show(mut task: Task) -> laravel::Result<Page> {
    task.load((Task::assignee, Task::taskable)).await?;

    Ok(inertia::render("Tasks/Show", props! { task }))
}

pub async fn edit(task: Task) -> laravel::Result<Page> {
    let (users, posts, products) = form_options().await?;

    Ok(inertia::render("Tasks/Edit", props! { task, users, posts, products }))
}

pub async fn update(mut task: Task, Valid(input): Valid<SaveTask>) -> laravel::Result<Redirect> {
    let (taskable_type, taskable_id) = taskable_of(&input).await?;

    update!(task {
        taskable_type,
        taskable_id,
        status: input.status.unwrap_or(TaskStatus::Pending),
        priority: input.priority.unwrap_or(TaskPriority::Medium),
        ..&input
    })
    .await?;

    inertia::flash("toast", "Task updated.")?;

    Ok(redirect!(show, &task))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    inertia::flash("toast", "Task deleted.")?;

    Ok(redirect!(index))
}

/// The submitted type and id, once the id names a row of that type.
async fn taskable_of(input: &SaveTask) -> laravel::Result<(MorphType<Taskable>, u64)> {
    let id = input.taskable_id;
    let found = match input.taskable_type {
        TaskableKind::Post => Post::query().filter(Post::id.eq(id)).exists().await?,
        TaskableKind::Product => Product::query().filter(Product::id.eq(id)).exists().await?,
    };

    if !found {
        invalid!(taskable_id => "The selected taskable id is invalid.");
    }

    Ok((input.taskable_type.morph(), id))
}

async fn form_options() -> laravel::Result<(Vec<NameOption>, Vec<PostOption>, Vec<NameOption>)> {
    let users = db::table("users").select(["id", "name"]).order_by("name").get().await?;
    let posts = db::table("posts")
        .select(["id", "title"])
        .order_by("title")
        .get()
        .await?;
    let products = db::table("products")
        .select(["id", "name"])
        .order_by("name")
        .get()
        .await?;

    Ok((users, posts, products))
}
