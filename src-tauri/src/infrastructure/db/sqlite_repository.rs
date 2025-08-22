
use rusqlite::params;

use crate::db::get_conn;
use crate::domain::connection;
use crate::errors::ServiceError;

pub struct SqliteRepository {}

impl SqliteRepository {
    pub fn new() -> Self {
        let conn = get_conn().unwrap();
        conn.execute(
            "
        create table if not exists connections (
            id integer primary key autoincrement,
            host text not null,
            port integer not null,
            password text,
            username text,
            connection_name text,
            separator text
            );
        ",
            [],
        )
        .unwrap();
        Self {}
    }
}

impl connection::repository::ConnectionRepository for SqliteRepository {
    fn insert_connection(
        &self,
        connection: &connection::connection::Connection,
    ) -> Result<usize, ServiceError> {
        let conn = get_conn()?;
        let mut stmt = conn.prepare(
            "
            insert into connections (host, port, password, username, connection_name, separator)
            values (?,?,?,?,?,?)
            ",
        )?;
        stmt.execute(params! {
          connection.host,
          connection.port,
          connection.password,
          connection.username,
          connection.connection_name,
          connection.separator,
        })
        .map(|id| id)
        .map_err(ServiceError::DbError)
    }

    fn update_connection(
        &self,
        id: i32,
        connection: &connection::connection::Connection,
    ) -> Result<usize, ServiceError> {
        let conn = get_conn()?;

        let mut stmt = conn.prepare(
            "
            update connections
            set host = ?, port = ?, password = ?, username = ?, connection_name = ?, separator = ?
            where id = ?
            ",
        )?;
        stmt.execute(params! {
          connection.host,
          connection.port,
          connection.password,
          connection.username,
          connection.connection_name,
          connection.separator,
          id,
        })
        .map(|id| id)
        .map_err(ServiceError::DbError)
    }

    fn delete_connection(&self, id: i32) -> Result<usize, ServiceError> {
        let conn = get_conn()?;

        let mut stmt = conn.prepare("delete from connections where id = ?")?;
        stmt.execute(params![id])
            .map(|id| id)
            .map_err(ServiceError::DbError)
    }

    fn get_connection_by_id(
        &self,
        id: i32,
    ) -> Result<Option<connection::connection::Connection>, ServiceError> {
        let conn = get_conn()?;

        let mut stmt = conn.prepare("select * from connections where id = ?")?;
        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            let connection = connection::connection::Connection {
                id: row.get(0)?,
                host: row.get(1)?,
                port: row.get(2)?,
                password: row.get(3)?,
                username: row.get(4)?,
                connection_name: row.get(5)?,
                separator: row.get(6)?,
            };
            Ok(Some(connection))
        } else {
            Ok(None)
        }
    }

    fn get_all_connections(&self) -> Result<Vec<connection::connection::Connection>, ServiceError> {
        let conn = get_conn()?;

        let mut stmt = conn.prepare("select * from connections")?;
        let mut rows = stmt.query_map([], |row| {
            Ok(connection::connection::Connection {
                id: row.get(0)?,
                host: row.get(1)?,
                port: row.get(2)?,
                password: row.get(3)?,
                username: row.get(4)?,
                connection_name: row.get(5)?,
                separator: row.get(6)?,
            })
        })?;

        let mut connections = Vec::new();
        while let Some(row) = rows.next().transpose()? {
            connections.push(row);
        }

        Ok(connections)
    }
}
