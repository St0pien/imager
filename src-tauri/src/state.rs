use tokio::sync::RwLock;

use sqlx::SqlitePool;

#[derive(Debug)]
pub struct AppState {
    pub db: RwLock<Option<SqlitePool>>,
}
