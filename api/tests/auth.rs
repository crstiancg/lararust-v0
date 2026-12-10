mod common;

use app::models::User;
use common::valid_product;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    for path in ["/products", "/products/create", "/products/1", "/products/1/edit"] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn guests_cannot_mutate_products(app: Application) {
    app.post("/products")
        .form(valid_product(&[]))
        .await
        .assert_redirect_to("/login");
    app.put("/products/1")
        .form(valid_product(&[]))
        .await
        .assert_redirect_to("/login");
    app.delete("/products/1").await.assert_redirect_to("/login");

    app.assert_database_empty("products").await;
}

#[laravel::test]
async fn logging_in_returns_the_user_to_the_page_they_wanted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let guest_visit = app.get("/products/create").await;
    guest_visit.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&guest_visit)
        .form(credentials(&user.email, "password"))
        .await
        .assert_redirect_to("/products/create");

    Ok(())
}

#[laravel::test]
async fn the_welcome_page_and_health_check_stay_public(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");

    app.get("/up").await.assert_ok();
}

#[laravel::test]
async fn the_login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn a_user_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/login").form(credentials(&user.email, "password")).await;

    response.assert_redirect_to("/products").assert_authenticated_as(&user);

    app.get("/products")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Index")
        .equals("auth.user.id", user.id);

    Ok(())
}

#[laravel::test]
async fn login_matches_the_email_case_insensitively(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;

    app.post("/login")
        .form(credentials("ADA@Example.com", "password"))
        .await
        .assert_redirect_to("/products")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_fails_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form(credentials(&user.email, "wrong-password"))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_fails_for_an_unknown_email(app: Application) {
    app.post("/login")
        .from("/login")
        .form(credentials("nobody@example.com", "password"))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
}

#[laravel::test]
async fn login_needs_an_email_and_a_password(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", ""), ("password", "")])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();
}

#[laravel::test]
async fn login_is_throttled_after_repeated_failures(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form(credentials(&user.email, "wrong-password"))
            .await
            .assert_invalid_messages(&[("email", "do not match")]);
    }

    app.post("/login")
        .from("/login")
        .form(credentials(&user.email, "password"))
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts")])
        .assert_guest();

    app.travel(2.minutes());

    app.post("/login")
        .form(credentials(&user.email, "password"))
        .await
        .assert_redirect_to("/products")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_successful_login_clears_the_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..4 {
        app.post("/login")
            .from("/login")
            .form(credentials(&user.email, "wrong-password"))
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form(credentials(&user.email, "password"))
        .await
        .assert_authenticated();

    for _ in 0..4 {
        app.post("/login")
            .from("/login")
            .form(credentials(&user.email, "wrong-password"))
            .await
            .assert_invalid_messages(&[("email", "do not match")]);
    }

    Ok(())
}

#[laravel::test]
async fn login_can_remember_the_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn login_does_not_remember_the_user_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form(credentials(&user.email, "password"))
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_missing("remember_web");

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_sent_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn a_user_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let login = app.post("/login").form(credentials(&user.email, "password")).await;
    login.assert_authenticated();

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/login").assert_guest();

    app.get("/products")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_log_out(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_shared_props_carry_the_user_without_secrets(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("auth.user.id", admin.id)
        .equals("auth.user.name", &admin.name)
        .equals("auth.user.email", &admin.email)
        .equals("auth.user.is_admin", true)
        .missing("auth.user.password")
        .missing("auth.user.remember_token");

    Ok(())
}

#[laravel::test]
async fn regular_users_are_not_admins(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.is_admin", false);

    Ok(())
}

#[laravel::test]
async fn the_shared_user_is_null_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("auth.user", json!(null));

    app.get("/").await.assert_inertia().equals("auth.user", json!(null));
}

fn credentials<'a>(email: &'a str, password: &'a str) -> [(&'a str, &'a str); 2] {
    [("email", email), ("password", password)]
}
