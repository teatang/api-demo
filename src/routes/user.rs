// 用户路由模块
// User routes module

use crate::db::{
    repository as db_repo, DbConnection,
};
use crate::db::{
    CreateUserRequest, UpdateUserRequest, UserResponse,
};
use crate::error::{ApiListResponse, ApiResponse, AppError};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};

/// 用户列表
/// User list
pub async fn list_users(
    State(pool): State<DbConnection>,
) -> Result<Json<ApiListResponse<UserResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let users = db_repo::get_all_users(&mut conn)?;

    // 获取每个用户关联的部门名称
    let mut results = Vec::new();
    for user in users {
        let dept_name = db_repo::get_department_name(&mut conn, user.department_id).unwrap_or(None);
        results.push(user.to_response(dept_name));
    }

    Ok(Json(ApiListResponse::success(results)))
}

/// 获取用户详情
/// Get user details
pub async fn get_user(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let user = db_repo::get_user_by_id(&mut conn, id)?;
    let dept_name = db_repo::get_department_name(&mut conn, user.department_id).unwrap_or(None);

    let response = user.to_response(dept_name);

    Ok(Json(ApiResponse::success(response)))
}

/// 创建用户
/// Create user
pub async fn create_user(
    State(pool): State<DbConnection>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), AppError> {
    // 参数验证
    if req.name.is_empty() {
        return Err(AppError::InvalidRequest("用户名称不能为空".to_string()));
    }
    if req.email.is_empty() {
        return Err(AppError::InvalidRequest("邮箱不能为空".to_string()));
    }

    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    // 如果指定了部门，验证部门是否存在
    if let Some(dept_id) = req.department_id {
        let _ = db_repo::get_department_by_id(&mut conn, dept_id)
            .map_err(|_| AppError::InvalidRequest("指定的部门不存在".to_string()))?;
    }

    let user = db_repo::create_user(&mut conn, req.name, req.email, req.department_id)?;
    let dept_name = db_repo::get_department_name(&mut conn, user.department_id).unwrap_or(None);
    let response = user.to_response(dept_name);

    Ok((StatusCode::CREATED, Json(ApiResponse::success(response))))
}

/// 更新用户
/// Update user
pub async fn update_user(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    // 如果指定了部门，验证部门是否存在
    if let Some(dept_id) = req.department_id {
        let _ = db_repo::get_department_by_id(&mut conn, dept_id)
            .map_err(|_| AppError::InvalidRequest("指定的部门不存在".to_string()))?;
    }

    let user = db_repo::update_user(&mut conn, id, req.name, req.email, req.department_id)?;
    let dept_name = db_repo::get_department_name(&mut conn, user.department_id).unwrap_or(None);
    let response = user.to_response(dept_name);

    Ok(Json(ApiResponse::success(response)))
}

/// 删除用户
/// Delete user
pub async fn delete_user(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    db_repo::delete_user(&mut conn, id)?;

    Ok(Json(ApiResponse::success_with_message((), "用户删除成功")))
}
