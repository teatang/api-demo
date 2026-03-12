// 部门路由模块
// Department routes module

use crate::db::{
    repository as db_repo, DbConnection,
};
use crate::db::{
    CreateDepartmentRequest, DepartmentResponse, UpdateDepartmentRequest,
};
use crate::error::{ApiListResponse, ApiResponse, AppError};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};

/// 部门列表
/// Department list
pub async fn list_departments(
    State(pool): State<DbConnection>,
) -> Result<Json<ApiListResponse<DepartmentResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let departments = db_repo::get_all_departments(&mut conn)?;

    // 获取每个部门的用户数量
    let mut results = Vec::new();
    for dept in departments {
        let user_count = db_repo::get_department_user_count(&mut conn, dept.id).unwrap_or(0);
        let mut response: DepartmentResponse = dept.into();
        response.user_count = user_count;
        results.push(response);
    }

    Ok(Json(ApiListResponse::success(results)))
}

/// 获取部门详情
/// Get department details
pub async fn get_department(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<DepartmentResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let dept = db_repo::get_department_by_id(&mut conn, id)?;
    let user_count = db_repo::get_department_user_count(&mut conn, dept.id).unwrap_or(0);

    let mut response: DepartmentResponse = dept.into();
    response.user_count = user_count;

    Ok(Json(ApiResponse::success(response)))
}

/// 创建部门
/// Create department
pub async fn create_department(
    State(pool): State<DbConnection>,
    Json(req): Json<CreateDepartmentRequest>,
) -> Result<(StatusCode, Json<ApiResponse<DepartmentResponse>>), AppError> {
    if req.name.is_empty() {
        return Err(AppError::InvalidRequest("部门名称不能为空".to_string()));
    }

    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let dept = db_repo::create_department(&mut conn, req.name, req.description)?;
    let response: DepartmentResponse = dept.into();

    Ok((StatusCode::CREATED, Json(ApiResponse::success(response))))
}

/// 更新部门
/// Update department
pub async fn update_department(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
    Json(req): Json<UpdateDepartmentRequest>,
) -> Result<Json<ApiResponse<DepartmentResponse>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    let dept = db_repo::update_department(&mut conn, id, req.name, req.description)?;
    let user_count = db_repo::get_department_user_count(&mut conn, dept.id).unwrap_or(0);

    let mut response: DepartmentResponse = dept.into();
    response.user_count = user_count;

    Ok(Json(ApiResponse::success(response)))
}

/// 删除部门
/// Delete department
pub async fn delete_department(
    State(pool): State<DbConnection>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let mut conn = pool.lock().map_err(|e| AppError::Database(e.to_string()))?;

    // 检查是否有用户关联该部门
    let user_count = db_repo::get_department_user_count(&mut conn, id)?;
    if user_count > 0 {
        return Err(AppError::InvalidRequest(
            "该部门下存在用户，无法删除".to_string(),
        ));
    }

    db_repo::delete_department(&mut conn, id)?;

    Ok(Json(ApiResponse::success_with_message((), "部门删除成功")))
}
