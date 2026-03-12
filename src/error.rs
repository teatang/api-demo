// 错误处理模块
// Error handling module

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// 应用错误类型
/// Application error type
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 数据库错误
    /// Database error
    #[error("Database error: {0}")]
    Database(String),

    /// 资源未找到
    /// Resource not found
    #[error("Resource not found: {0}")]
    NotFound(String),

    /// 请求参数错误
    /// Invalid request parameter
    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    /// 内部服务器错误
    /// Internal server error
    #[error("Internal server error: {0}")]
    Internal(String),
}

/// 实现 axum 的 IntoResponse trait
/// Implement IntoResponse trait for axum
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Database(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}

/// API 响应成功结构体
/// API response success structure
#[derive(serde::Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    /// 创建成功响应
    /// Create success response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    /// 创建带消息的成功响应
    /// Create success response with message
    pub fn success_with_message(data: T, message: &str) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: Some(message.to_string()),
        }
    }
}

/// API 列表响应结构体
/// API list response structure
#[derive(serde::Serialize)]
pub struct ApiListResponse<T> {
    pub success: bool,
    pub data: Vec<T>,
    pub total: usize,
}

impl<T> ApiListResponse<T> {
    /// 创建列表响应
    /// Create list response
    pub fn success(data: Vec<T>) -> Self {
        let total = data.len();
        Self {
            success: true,
            data,
            total,
        }
    }
}
