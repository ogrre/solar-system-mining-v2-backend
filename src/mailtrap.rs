use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::mail::{Email, SentMessage, Transport};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor, address::Envelope};

#[derive(Clone, Section)]
pub struct MailtrapSettings {
    #[env("MAILTRAP_SMTP_HOST", default = "sandbox.smtp.mailtrap.io")]
    host: String,
    #[env("MAILTRAP_SMTP_PORT", default = 2525)]
    port: u16,
    #[env("MAILTRAP_SMTP_USERNAME", default = "")]
    username: String,
    #[env("MAILTRAP_SMTP_PASSWORD", default = "")]
    password: String,
}

pub struct MailtrapServiceProvider;

impl ServiceProvider for MailtrapServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(MailtrapSettings::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.mail().extend("mailtrap", async |app, _mailer| {
            let settings = app.config().section::<MailtrapSettings>().clone();
            MailtrapTransport::new(settings)
        });
    }
}

pub struct MailtrapTransport {
    smtp: AsyncSmtpTransport<Tokio1Executor>,
}

impl MailtrapTransport {
    fn new(settings: MailtrapSettings) -> laravel::Result<Self> {
        if settings.username.is_empty() || settings.password.is_empty() {
            return Err(laravel::Error::new(
                500,
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "MAILTRAP_SMTP_USERNAME and MAILTRAP_SMTP_PASSWORD must be configured",
                ),
            ));
        }

        let smtp = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&settings.host)
            .map_err(|error| laravel::Error::new(500, error))?
            .port(settings.port)
            .credentials(Credentials::new(settings.username, settings.password))
            .build();

        Ok(Self { smtp })
    }
}

impl Transport for MailtrapTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let from = email
            .from()
            .email()
            .parse()
            .map_err(|error| laravel::Error::new(500, error))?;
        let recipients = email
            .to()
            .iter()
            .chain(email.cc())
            .chain(email.bcc())
            .map(|recipient| recipient.email().parse())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| laravel::Error::new(500, error))?;
        let envelope = Envelope::new(Some(from), recipients).map_err(|error| laravel::Error::new(500, error))?;
        let mime = email.to_mime().await?;

        self.smtp
            .send_raw(&envelope, &mime)
            .await
            .map_err(|error| laravel::Error::new(502, error))?;

        Ok(SentMessage::new(email.id()))
    }
}
