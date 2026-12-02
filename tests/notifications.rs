use laravel::mail;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::jobs::send_invitation_email::SendInvitationEmail;
use app::mail::member_invited::MemberInvited;
use app::models::User;

#[laravel::test]
async fn invitation_email_job_sends_the_accept_link(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let mail = mail::fake();

    SendInvitationEmail {
        email: "invitee@example.com".to_string(),
        organization_name: "Acme".to_string(),
        role: "member".to_string(),
        accept_url: "http://127.0.0.1:8000/invitations/token123/accept".to_string(),
    }
    .handle()
    .await?;

    mail.assert_sent_where::<MemberInvited>(|sent| {
        sent.has_to("invitee@example.com") && sent.text().unwrap_or_default().contains("/invitations/token123/accept")
    });

    Ok(())
}

#[laravel::test]
async fn creating_an_invitation_dispatches_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    app.post(format!("/api/v1/organizations/{}/invitations", organization.id))
        .acting_as(&owner)
        .json(json!({ "email": "new-member@example.com", "role": "member" }))
        .await
        .assert_ok();

    // Queue runs sync in tests, so the dispatched job has already sent.
    mail.assert_sent::<MemberInvited>();

    Ok(())
}
