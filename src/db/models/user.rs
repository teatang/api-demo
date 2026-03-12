// 用户模型定义
// User model definition

use serde::{Deserialize, Serialize};

/// 用户结构体
/// User struct
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub department_id: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}

/// 创建用户请求体
/// Create user request body
#[derive(Deserialize, Debug, Clone)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub department_id: Option<i32>,
}

/// 更新用户请求体
/// Update user request body
#[derive(Deserialize, Debug, Clone)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub department_id: Option<i32>,
}

/// 用户响应体（包含部门名称）
/// User response with department name
#[derive(Serialize, Debug)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub department_id: Option<i32>,
    pub department_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl User {
    /// 转换为响应体
    /// Convert to response body
    pub fn to_response(&self, department_name: Option<String>) -> UserResponse {
        UserResponse {
            id: self.id,
            name: self.name.clone(),
            email: self.email.clone(),
            department_id: self.department_id,
            department_name,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
        }
    }
}
