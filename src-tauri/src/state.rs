use std::sync::Mutex;

use rusqlite::Connection;

#[derive(Debug)]
pub struct AppState {
    pub sql: Mutex<Option<Connection>>,
}
