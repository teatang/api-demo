// 部门模型定义
// Department model definition

use serde::{Deserialize, Serialize};

/// 部门结构体
/// Department struct
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Department {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// 创建部门请求体
/// Create department request body
#[derive(Deserialize, Debug, Clone)]
pub struct CreateDepartmentRequest {
    pub name: String,
    pub description: Option<String>,
}

/// 更新部门请求体
/// Update department request body
#[derive(Deserialize, Debug, Clone)]
pub struct UpdateDepartmentRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

/// 部门响应体（包含关联的用户数量）
/// Department response with user count
#[derive(Serialize, Debug)]
pub struct DepartmentResponse {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub user_count: i64,
}

impl From<Department> for DepartmentResponse {
    fn from(dept: Department) -> Self {
        Self {
            id: dept.id,
            name: dept.name,
            description: dept.description,
            created_at: dept.created_at,
            updated_at: dept.updated_at,
            user_count: 0,
        }
    }
}
