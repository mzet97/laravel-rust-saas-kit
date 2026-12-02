use laravel::mail::{Mailable, Message};

/// Invitation e-mail (SPEC-011 first consumer). The plain token appears
/// only here and in the one-time API response — at rest it is hashed.
pub struct MemberInvited {
    pub organization_name: String,
    pub accept_url: String,
    pub role: String,
}

impl Mailable for MemberInvited {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(format!("You've been invited to {}", self.organization_name))
            .text(format!(
                "You've been invited to join {} as {}.\n\nAccept your invitation within 7 days:\n{}\n\nIf you weren't expecting this, you can ignore this email.",
                self.organization_name, self.role,
                self.accept_url
            )))
    }
}
