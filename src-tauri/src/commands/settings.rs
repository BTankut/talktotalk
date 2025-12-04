use std::collections::HashMap;

use crate::database;

#[tauri::command]
pub async fn get_setting(key: String) -> Result<Option<String>, String> {
    database::settings::get(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_setting(key: String, value: String) -> Result<(), String> {
    tracing::info!("Setting saved: {} = {}", key, value);
    database::settings::set(&key, &value).map_err(|e| {
        tracing::error!("Failed to save setting {}: {}", key, e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn get_all_settings() -> Result<HashMap<String, String>, String> {
    match database::settings::get_all() {
        Ok(settings) => {
            let mut map: HashMap<String, String> = settings
                .into_iter()
                .map(|s| (s.key, s.value))
                .collect();

            // Migrate any legacy camelCase keys to snake_case to keep the DB canonical
            let legacy_keys = [
                ("defaultTargetLanguage", "default_target_language"),
                ("useGpu", "use_gpu"),
                ("maxMemoryMb", "max_memory_mb"),
                ("exportFormat", "export_format"),
                ("exportQuality", "export_quality"),
                ("theme", "theme"),
            ];

            let mut migrated = 0;
            for (legacy, canonical) in legacy_keys {
                if let Some(val) = map.get(legacy).cloned() {
                    // Upsert the canonical key in the DB
                    if let Err(e) = database::settings::set(canonical, &val) {
                        tracing::warn!("Failed to migrate legacy setting {} -> {}: {}", legacy, canonical, e);
                    } else {
                        map.insert(canonical.to_string(), val);
                        migrated += 1;
                    }
                }
            }

            tracing::info!(
                "Loaded {} settings from DB (migrated {} legacy keys): {:?}",
                map.len(),
                migrated,
                map
            );
            Ok(map)
        }
        Err(e) => {
            tracing::error!("Failed to load settings: {}", e);
            Err(e.to_string())
        }
    }
}
