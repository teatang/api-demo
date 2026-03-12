// 数据库 schema 定义
// Database schema definition

use diesel::prelude::*;
use diesel::SqliteConnection;

/// 初始化数据库连接池
/// Initialize database connection pool
pub fn init_db_pool(database_url: &str) -> Result<diesel::r2d2::Pool<diesel::r2d2::ConnectionManager<SqliteConnection>>, diesel::r2d2::PoolError> {
    let manager = diesel::r2d2::ConnectionManager::<SqliteConnection>::new(database_url);
    diesel::r2d2::Pool::builder()
        .build(manager)
}

/// 创建数据库表
/// Create database tables
pub fn create_tables(conn: &mut SqliteConnection) -> Result<(), diesel::result::Error> {
    // 创建部门表
    diesel::sql_query(
        r#"
        CREATE TABLE IF NOT EXISTS departments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )
        "#,
    )
    .execute(conn)?;

    // 创建用户表
    diesel::sql_query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            department_id INTEGER,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now')),
            FOREIGN KEY (department_id) REFERENCES departments(id)
        )
        "#,
    )
    .execute(conn)?;

    Ok(())
}
