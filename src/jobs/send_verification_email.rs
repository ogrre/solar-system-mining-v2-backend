use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::models::User;

#[derive(Queueable)]
pub struct SendVerificationEmail {
    pub user_id: u64,
    pub verification_url: String,
}

#[job]
impl SendVerificationEmail {
    pub async fn handle(self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;

        if user.has_verified_email() {
            return Ok(());
        }

        mail::to(&user)
            .queue(VerificationEmail {
                url: self.verification_url,
            })
            .await
    }
}
