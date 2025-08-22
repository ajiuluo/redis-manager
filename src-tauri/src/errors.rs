use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error("数据库错误: {0}")]
    DbError(#[from] rusqlite::Error),

    #[error("数据库连接池错误: {0}")]
    DbPoolError(#[from] r2d2::Error),



    #[error("Redis连接池错误: {0}")]
    RedisPoolError(#[from] r2d2_redis::redis::RedisError),


    #[error("记录不存在")]
    NotFound,

    #[error("参数错误: {0}")]
    InvalidInput(String),

    #[error("Redis连接错误: {0}")]
    RedisConnError(String),
}
