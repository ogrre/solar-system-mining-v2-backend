use laravel::event::Event;

#[derive(Event)]
pub struct AccountRegistered {
    pub user_id: u64,
    pub verification_url: String,
}
