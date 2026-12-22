use laravel::config::Env;
use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self};

#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);
    mail.add_mailer("mailtrap", MailerConfig::custom("mailtrap"));
    mail
}
