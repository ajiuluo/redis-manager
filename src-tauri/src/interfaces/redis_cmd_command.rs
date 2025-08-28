use std::sync::Arc;

use crate::application::{query::{redis_info::RedisInfo, tree_node::Tree}, redis_cmd_service::RedisCmdService};

#[tauri::command]
pub fn command_get_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
) -> Result<String, String> {
    let value = svc.get(id, db, &key).map_err(|e| e.to_string())?;
    Ok(if let Some(value) = value {
        value
    } else {
        "".to_string()
    })
}

#[tauri::command]
pub fn command_set_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    value: String,
) -> Result<(), String> {
    svc.set(id, db, &key, &value).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn command_keys(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
) -> Result<Vec<String>, String> {
    let keys = svc.keys(id, db).map_err(|e| e.to_string())?;
    Ok(keys)
}

#[tauri::command]
pub fn command_keys_tree(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
) -> Result<Vec<Tree>, String> {
    let tree = svc.keys_tree(id, db).map_err(|e| e.to_string())?;
    Ok(tree)
}

#[tauri::command]
pub fn command_close_connection(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<(), String> {
    svc.close_connection(id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn command_info(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<RedisInfo, String> {
    let info = svc.info(id).map_err(|e| e.to_string())?;
    Ok(info)
}
