mod posts;
mod products;
mod tasks;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    products::products().await?;
    posts::posts().await?;
    tasks::tasks().await?;

    Ok(())
}

// Demo accounts; every password is "password"...
async fn users() -> laravel::Result<()> {
    let accounts = [
        ("Demo Admin", "admin@example.com", true),
        ("Ada Lovelace", "ada@example.com", false),
        ("Grace Hopper", "grace@example.com", false),
        ("Linus Torvalds", "linus@example.com", false),
        ("Margaret Hamilton", "margaret@example.com", false),
    ];

    for (name, email, is_admin) in accounts {
        create!(User::factory() { name: name, email: email, is_admin: is_admin }).await?;
    }

    Ok(())
}
