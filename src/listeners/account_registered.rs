use laravel::event::{Event, listener};

use crate::events::AccountRegistered;
use crate::jobs::SendVerificationEmail;

#[listener]
pub async fn queue_verification_email(event: Event<AccountRegistered>) -> laravel::Result<()> {
    SendVerificationEmail {
        user_id: event.user_id,
        verification_url: event.verification_url.clone(),
    }
    .dispatch()
    .await?;

    Ok(())
}
