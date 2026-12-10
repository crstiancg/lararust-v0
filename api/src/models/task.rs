use laravel::model::{
    BelongsTo, Changes, Draft, Faker, Hooks, IntoCreate, MorphTo, MorphType, create, factory, model, morph,
};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Post, Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

/// What a task can be about.
#[morph]
pub enum Taskable {
    Post(Post),
    Product(Product),
}

#[model(hooks)]
pub struct Task {
    pub id: u64,
    pub user_id: Option<u64>,
    pub taskable_type: MorphType<Taskable>,
    pub taskable_id: u64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub status: TaskStatus,
    #[default]
    pub priority: TaskPriority,
    pub due_date: Option<Date>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub assignee: BelongsTo<Option<User>>,
    #[morph_to]
    pub taskable: MorphTo<Taskable>,
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            taskable: Post::factory(),
            title: fake.sentence(),
            status: TaskStatus::Pending,
            priority: TaskPriority::Medium,
        })
    }

    pub fn in_progress(self) -> Self {
        self.state(|task, _| task.status(TaskStatus::InProgress))
    }

    pub fn done(self) -> Self {
        self.state(|task, _| task.status(TaskStatus::Done))
    }

    pub fn high_priority(self) -> Self {
        self.state(|task, _| task.priority(TaskPriority::High))
    }

    pub fn overdue(self) -> Self {
        self.state(|task, _| task.due_date(laravel::time::today().saturating_sub(7.days())))
    }
}

impl Hooks for Task {
    async fn creating(task: &mut Draft<Self>) -> laravel::Result<()> {
        let done = task.get(Task::status) == Some(&TaskStatus::Done);
        let stamped = task.get(Task::completed_at).is_some_and(Option::is_some);

        if done && !stamped {
            task.set(Task::completed_at, Some(laravel::now().timestamp()));
        }

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        if self.status != TaskStatus::Done {
            self.completed_at = None;
        } else if self.completed_at.is_none() {
            self.completed_at = Some(laravel::now().timestamp());
        }

        Ok(())
    }
}
