use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn users_can_register_and_reach_the_dashboard(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn login_rejects_wrong_passwords(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_login_attempts_from_one_ip_are_throttled(app: Application) {
    for _ in 0..10 {
        app.post("/login")
            .from("/login")
            .with_ip([203, 0, 113, 7])
            .form([("email", "missing@example.com"), ("password", "incorrect")])
            .await
            .assert_redirect_back();
    }

    app.post("/login")
        .from("/login")
        .with_ip([203, 0, 113, 7])
        .form([("email", "missing@example.com"), ("password", "incorrect")])
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}
