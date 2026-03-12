// 数据库操作模块
// Database operations module

use crate::db::models::*;
use crate::error::AppError;
use chrono::Utc;
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};

/// 数据库连接类型别名
/// Database connection type alias
pub type DbConnection = Arc<Mutex<Connection>>;

// ==================== 部门操作 ====================
// ==================== Department Operations ====================

/// 初始化数据库连接
/// Initialize database connection
pub fn init_db(database_url: &str) -> Result<DbConnection, AppError> {
    let conn = Connection::open(database_url)
        .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Arc::new(Mutex::new(conn)))
}

/// 初始化数据库表
/// Initialize database tables
pub fn init_tables(conn: &Connection) -> Result<(), AppError> {
    // 创建部门表
    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS departments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )
        "#,
        [],
    )
    .map_err(|e| AppError::Database(e.to_string()))?;

    // 创建用户表
    conn.execute(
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
        [],
    )
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(())
}

/// 创建部门
/// Create department
pub fn create_department(
    conn: &mut Connection,
    name: String,
    description: Option<String>,
) -> Result<Department, AppError> {
    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    conn.execute(
        "INSERT INTO departments (name, description, created_at, updated_at) VALUES (?, ?, ?, ?)",
        params![name, description, now, now],
    )
    .map_err(|e| AppError::Database(e.to_string()))?;

    let id = conn.last_insert_rowid();
    get_department_by_id(conn, id as i32)
}

/// 获取所有部门列表
/// Get all departments
pub fn get_all_departments(conn: &mut Connection) -> Result<Vec<Department>, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, name, description, created_at, updated_at FROM departments ORDER BY id DESC")
        .map_err(|e| AppError::Database(e.to_string()))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Department {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })
        .map_err(|e| AppError::Database(e.to_string()))?;

    let mut departments = Vec::new();
    for row in rows {
        departments.push(row.map_err(|e| AppError::Database(e.to_string()))?);
    }

    Ok(departments)
}

/// 根据ID获取部门
/// Get department by ID
pub fn get_department_by_id(conn: &mut Connection, id: i32) -> Result<Department, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, name, description, created_at, updated_at FROM departments WHERE id = ?")
        .map_err(|e| AppError::Database(e.to_string()))?;

    stmt.query_row([id], |row| {
        Ok(Department {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("Department {} not found", id)),
        _ => AppError::Database(e.to_string()),
    })
}

/// 更新部门
/// Update department
pub fn update_department(
    conn: &mut Connection,
    id: i32,
    name: Option<String>,
    description: Option<String>,
) -> Result<Department, AppError> {
    // 检查部门是否存在
    let _ = get_department_by_id(conn, id)?;

    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // 构建动态更新语句
    let mut updates = Vec::new();
    if name.is_some() {
        updates.push("name = ?");
    }
    if description.is_some() {
        updates.push("description = ?");
    }
    updates.push("updated_at = ?");

    let sql = format!("UPDATE departments SET {} WHERE id = ?", updates.join(", "));

    let mut stmt = conn.prepare(&sql).map_err(|e| AppError::Database(e.to_string()))?;

    let mut param_idx = 0;
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(ref n) = name {
        params_vec.push(Box::new(n.clone()));
        param_idx += 1;
    }
    if let Some(ref d) = description {
        params_vec.push(Box::new(d.clone()));
        param_idx += 1;
    }
    params_vec.push(Box::new(now));
    params_vec.push(Box::new(id));

    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    stmt.execute(params_refs.as_slice())
        .map_err(|e| AppError::Database(e.to_string()))?;

    drop(stmt);
    get_department_by_id(conn, id)
}

/// 删除部门
/// Delete department
pub fn delete_department(conn: &mut Connection, id: i32) -> Result<(), AppError> {
    // 检查部门是否存在
    let _ = get_department_by_id(conn, id)?;

    conn.execute("DELETE FROM departments WHERE id = ?", [id])
        .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(())
}

/// 获取部门用户数量
/// Get user count for department
pub fn get_department_user_count(conn: &mut Connection, dept_id: i32) -> Result<i64, AppError> {
    let mut stmt = conn
        .prepare("SELECT COUNT(*) FROM users WHERE department_id = ?")
        .map_err(|e| AppError::Database(e.to_string()))?;

    let count: i64 = stmt
        .query_row([dept_id], |row| row.get(0))
        .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(count)
}

// ==================== 用户操作 ====================
// ==================== User Operations ====================

/// 创建用户
/// Create user
pub fn create_user(
    conn: &mut Connection,
    name: String,
    email: String,
    department_id: Option<i32>,
) -> Result<User, AppError> {
    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    conn.execute(
        "INSERT INTO users (name, email, department_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        params![name, email, department_id, now, now],
    )
    .map_err(|e| AppError::Database(e.to_string()))?;

    let id = conn.last_insert_rowid();
    get_user_by_id(conn, id as i32)
}

/// 获取所有用户列表
/// Get all users
pub fn get_all_users(conn: &mut Connection) -> Result<Vec<User>, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, name, email, department_id, created_at, updated_at FROM users ORDER BY id DESC")
        .map_err(|e| AppError::Database(e.to_string()))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                department_id: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| AppError::Database(e.to_string()))?;

    let mut users = Vec::new();
    for row in rows {
        users.push(row.map_err(|e| AppError::Database(e.to_string()))?);
    }

    Ok(users)
}

/// 根据ID获取用户
/// Get user by ID
pub fn get_user_by_id(conn: &mut Connection, id: i32) -> Result<User, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, name, email, department_id, created_at, updated_at FROM users WHERE id = ?")
        .map_err(|e| AppError::Database(e.to_string()))?;

    stmt.query_row([id], |row| {
        Ok(User {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            department_id: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    })
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("User {} not found", id)),
        _ => AppError::Database(e.to_string()),
    })
}

/// 更新用户
/// Update user
pub fn update_user(
    conn: &mut Connection,
    id: i32,
    name: Option<String>,
    email: Option<String>,
    department_id: Option<i32>,
) -> Result<User, AppError> {
    // 检查用户是否存在
    let _ = get_user_by_id(conn, id)?;

    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // 构建动态更新语句
    let mut updates = Vec::new();
    if name.is_some() {
        updates.push("name = ?");
    }
    if email.is_some() {
        updates.push("email = ?");
    }
    if department_id.is_some() {
        updates.push("department_id = ?");
    }
    updates.push("updated_at = ?");

    let sql = format!("UPDATE users SET {} WHERE id = ?", updates.join(", "));

    let mut stmt = conn.prepare(&sql).map_err(|e| AppError::Database(e.to_string()))?;

    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(ref n) = name {
        params_vec.push(Box::new(n.clone()));
    }
    if let Some(ref e) = email {
        params_vec.push(Box::new(e.clone()));
    }
    if let Some(ref d) = department_id {
        params_vec.push(Box::new(Some(*d)));
    }
    // 只有当 department_id 参数被传入时，才处理 None 值
    // 如果 department_id 没有在 Option 外部被指定为 None，则不更新该字段

    // 只有当有需要更新的字段时，才执行更新
    if params_vec.is_empty() {
        // 没有字段需要更新，直接返回原记录
        drop(stmt);
        return get_user_by_id(conn, id);
    }

    params_vec.push(Box::new(now));
    params_vec.push(Box::new(id));

    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    stmt.execute(params_refs.as_slice())
        .map_err(|e| AppError::Database(e.to_string()))?;

    drop(stmt);
    get_user_by_id(conn, id)
}

/// 删除用户
/// Delete user
pub fn delete_user(conn: &mut Connection, id: i32) -> Result<(), AppError> {
    // 检查用户是否存在
    let _ = get_user_by_id(conn, id)?;

    conn.execute("DELETE FROM users WHERE id = ?", [id])
        .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(())
}

/// 根据部门ID获取部门名称
/// Get department name by ID
pub fn get_department_name(conn: &mut Connection, dept_id: Option<i32>) -> Result<Option<String>, AppError> {
    if let Some(id) = dept_id {
        let mut stmt = conn
            .prepare("SELECT name FROM departments WHERE id = ?")
            .map_err(|e| AppError::Database(e.to_string()))?;

        let result = stmt.query_row([id], |row| row.get(0)).ok();
        Ok(result)
    } else {
        Ok(None)
    }
}
