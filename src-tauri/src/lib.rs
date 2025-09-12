pub mod application;
pub mod cache;
pub mod db;
pub mod domain;
pub mod errors;
pub mod infrastructure;
pub mod interfaces;
use std::sync::Arc;

use crate::{
    application::{connection_service::ConnectionService, redis_cmd_service::RedisCmdService},
    infrastructure::db::sqlite_repository::SqliteRepository,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let connection_repo = Arc::new(SqliteRepository::new());
    let connection_svc = Arc::new(ConnectionService::new(connection_repo.clone()));
    let redis_cmd_svc = Arc::new(RedisCmdService::new(connection_repo.clone()));

    tauri::Builder::default()
        .manage(redis_cmd_svc)
        .manage(connection_svc)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            interfaces::connection_command::command_create_connection,
            interfaces::connection_command::command_delete_connection,
            interfaces::connection_command::command_get_connections,
            interfaces::connection_command::command_update_connection,
            interfaces::connection_command::command_test_connection,
            interfaces::redis_cmd_command::command_keys,
            interfaces::redis_cmd_command::command_set_value,
            interfaces::redis_cmd_command::command_get_value,
            interfaces::redis_cmd_command::command_close_connection,
            interfaces::redis_cmd_command::command_ttl,
            interfaces::redis_cmd_command::command_db_size,
            interfaces::redis_cmd_command::command_info,
            interfaces::redis_cmd_command::command_keys_tree,
            interfaces::redis_cmd_command::command_zrange_with_scores,
            interfaces::redis_cmd_command::command_zrevrange_with_scores,
            interfaces::redis_cmd_command::command_zadd,
            interfaces::redis_cmd_command::command_zrem,
            interfaces::redis_cmd_command::command_zscore,
            interfaces::redis_cmd_command::command_zcard,
            interfaces::redis_cmd_command::command_key_type,
            interfaces::redis_cmd_command::command_lpush,
            interfaces::redis_cmd_command::command_rpush,
            interfaces::redis_cmd_command::command_lset,
            interfaces::redis_cmd_command::command_lrem,
            interfaces::redis_cmd_command::command_sadd,
            interfaces::redis_cmd_command::command_srem,
            interfaces::redis_cmd_command::command_hset,
            interfaces::redis_cmd_command::command_hget,
            interfaces::redis_cmd_command::command_hdel,
            interfaces::redis_cmd_command::command_ping,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
