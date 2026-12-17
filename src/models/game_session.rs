use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct GameSession {
    pub id: u64,
    pub company_id: u64,
    pub status: String,
    pub started_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
