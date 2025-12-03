use std::collections::HashMap;

use crate::database;

#[tauri::command]
pub async fn get_setting(key: String) -> Result<Option<String>, String> {
    database::settings::get(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_setting(key: String, value: String) -> Result<(), String> {
    database::settings::set(&key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_all_settings() -> Result<HashMap<String, String>, String> {
    let settings = database::settings::get_all().map_err(|e| e.to_string())?;

    let map: HashMap<String, String> = settings
        .into_iter()
        .map(|s| (s.key, s.value))
        .collect();

    Ok(map)
}
