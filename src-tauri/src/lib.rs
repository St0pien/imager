use sqlx::{migrate::MigrateDatabase, sqlite::SqlitePoolOptions};
use state::AppState;
use tauri::{App, Manager, State};
use tokio::sync::RwLock;
mod state;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
async fn db_init(state: State<'_, AppState>, name: &str) -> Result<String, ()> {
    println!("{:?}", state);
    let my_db = state.db.read().await;
    if let Some(existing_db) = my_db.as_ref() {
        println!("Db exists{:?}", existing_db);
        return Ok("Done".to_string());
    }

    drop(my_db);

    let db_url = format!("sqlite:///home/st0pien/repos/imager/{name}.db");

    if !sqlx::Sqlite::database_exists(&db_url)
        .await
        .unwrap_or(false)
    {
        println!("Here's good");
        sqlx::Sqlite::create_database(&db_url)
            .await
            .expect("Failed to create a database")
    }
    println!("Step 1");

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to db");

    let mut db = state.db.write().await;

    *db = Some(pool);

    println!("{:?}", state);

    Ok("Done".to_string())
}

fn app_setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(AppState {
        db: RwLock::new(None),
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(app_setup)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![db_init])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
