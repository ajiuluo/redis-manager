use std::sync::Arc;

use crate::application::redis_cmd_service::RedisCmdService;

#[tauri::command]
pub fn command_get_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
    key: String,
) -> Result<String, String> {
    let value = svc.get(id, &key).map_err(|e| e.to_string())?;
    Ok(if let Some(value) = value {
        value
    } else {
        "".to_string()
    })
}

#[tauri::command]
pub fn command_set_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
    key: String,
    value: String,
) -> Result<(), String> {
    svc.set(id, &key, &value).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn command_keys(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<Vec<String>, String> {
    let keys = svc.keys(id).map_err(|e| e.to_string())?;
    Ok(keys)
}

#[tauri::command]
pub fn command_close_connection(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<(), String> {
    svc.close_connection(id).map_err(|e| e.to_string())?;
    Ok(())
}
