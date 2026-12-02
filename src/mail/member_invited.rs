use laravel::mail::{Mailable, Message};

/// Invitation e-mail (SPEC-011 first consumer). The plain token appears
/// only here and in the one-time API response — at rest it is hashed.
pub struct MemberInvited {
    pub organization_name: String,
    pub accept_url: String,
    pub role: String,
    pub locale: String,
}

impl Mailable for MemberInvited {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::invitation_subject(
                &self.locale,
                &self.organization_name,
            ))
            .text(crate::support::i18n::invitation_body(
                &self.locale,
                &self.organization_name,
                &self.role,
                &self.accept_url,
            )))
    }
}
