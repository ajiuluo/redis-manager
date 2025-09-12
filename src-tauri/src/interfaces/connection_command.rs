use std::sync::Arc;

use crate::{
    application::connection_service::ConnectionService, domain::connection::connection::Connection,
};

#[tauri::command]
pub fn command_create_connection(
    svc: tauri::State<'_, Arc<ConnectionService>>,
    conn: Connection,
) -> Result<String, String> {
    svc.create_connection(conn).map_err(|e| e.to_string())?;

    Ok("success".to_string())
}

#[tauri::command]
pub fn command_update_connection(
    svc: tauri::State<'_, Arc<ConnectionService>>,
    conn: Connection,
) -> Result<String, String> {
    svc.update_connection(conn).map_err(|e| e.to_string())?;
    Ok("success".to_string())
}

#[tauri::command]
pub fn command_delete_connection(
    svc: tauri::State<'_, Arc<ConnectionService>>,
    id: i32,
) -> Result<String, String> {
    svc.delete_connection(id).map_err(|e| e.to_string())?;
    Ok("success".to_string())
}

#[tauri::command]
pub fn command_get_connections(
    svc: tauri::State<'_, Arc<ConnectionService>>,
) -> Result<Vec<Connection>, String> {
    let connections = svc.get_all_connections().map_err(|e| e.to_string())?;
    Ok(connections)
}

#[tauri::command]
pub fn command_test_connection(
    svc: tauri::State<'_, Arc<ConnectionService>>,
    conn: Connection,
) -> Result<String, String> {
    svc.test_connection(conn).map_err(|e| e.to_string())?;
    Ok("success".to_string())
}
