use laravel::model::{create, joined};
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Featured, Post, Product, User};

pub async fn posts() -> laravel::Result<()> {
    let authors = User::query().order_by(User::id).get().await?;
    let catalog = Product::query().order_by(Product::id).get().await?;

    let now = laravel::now();
    let past = Some(now.minus(48.hours()).timestamp());
    let future = Some(now.plus(5.days()).timestamp());

    // Title, author and product indexes into the seeded users and products, and when it goes live.
    let stories: [(&str, usize, Option<Timestamp>, &[usize]); 8] = [
        ("The Best Mechanical Keyboards This Year", 0, past, &[0, 2, 7]),
        ("Building a Home Office on a Budget", 1, past, &[3, 7, 8, 11]),
        ("Desk Setup Essentials for Remote Work", 2, past, &[1, 3, 4, 6, 10]),
        ("Ergonomics: Protect Your Back and Wrists", 0, past, &[2, 11]),
        ("Gear We Are Testing Next Month", 3, None, &[14, 15, 16]),
        ("Audio Gear for Calls and Podcasts", 4, None, &[4, 12, 14]),
        ("Black Friday Tech Preview", 1, future, &[1, 4, 9, 10]),
        ("Smart Home Office Upgrades", 2, future, &[5, 9, 13]),
    ];

    for (title, author, published_at, featured) in stories {
        let post = create!(Post {
            author: &authors[author],
            title,
            slug: title.to_lowercase().replace(' ', "-"),
            body: format!("Hands-on notes, specs, and recommendations: {title}."),
            published_at,
        })
        .await?;

        let rows: Vec<_> = featured
            .iter()
            .enumerate()
            .map(|(position, &index)| {
                let note = (position == 0).then(|| "Our top pick".to_owned());

                (
                    catalog[index].id,
                    joined!(Featured {
                        position: position as i64 + 1,
                        note
                    }),
                )
            })
            .collect();

        post.products().sync(rows).await?;
    }

    Ok(())
}
