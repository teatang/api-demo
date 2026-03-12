// 主入口文件
// Main entry file

mod db;
mod error;
mod logging;
mod routes;

use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};
use db::DbConnection;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// 从环境变量获取配置
/// Get configuration from environment variables
fn get_config() -> (String, u16, String, String) {
    // 加载 .env 文件
    // Load .env file
    dotenv::dotenv().ok();

    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .unwrap_or(8080);
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "data/api.db".to_string());
    let log_dir = std::env::var("LOG_DIR").unwrap_or_else(|_| "data/logs".to_string());

    (host, port, database_url, log_dir)
}

/// 初始化数据库
/// Initialize database
fn init_database(database_url: &str) -> Result<DbConnection, Box<dyn std::error::Error>> {
    // 确保 data 目录存在
    let data_dir = std::path::Path::new("data");
    if !data_dir.exists() {
        std::fs::create_dir_all(data_dir)?;
    }

    // 初始化数据库连接
    let conn = rusqlite::Connection::open(database_url)?;

    // 创建表
    db::repository::init_tables(&conn).unwrap();

    Ok(std::sync::Arc::new(std::sync::Mutex::new(conn)))
}

/// 创建路由
/// Create router
fn create_router(pool: DbConnection) -> Router {
    // 部门路由
    let department_routes = Router::new()
        .route("/api/departments", get(routes::list_departments))
        .route("/api/departments", post(routes::create_department))
        .route("/api/departments/:id", get(routes::get_department))
        .route("/api/departments/:id", put(routes::update_department))
        .route("/api/departments/:id", delete(routes::delete_department));

    // 用户路由
    let user_routes = Router::new()
        .route("/api/users", get(routes::list_users))
        .route("/api/users", post(routes::create_user))
        .route("/api/users/:id", get(routes::get_user))
        .route("/api/users/:id", put(routes::update_user))
        .route("/api/users/:id", delete(routes::delete_user));

    // 健康检查路由
    let health_routes = Router::new().route("/health", get(health_check));

    // 合并所有路由
    Router::new()
        .merge(health_routes)
        .merge(department_routes)
        .merge(user_routes)
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(api_log_middleware))
        .with_state(pool)
}

/// API 日志中间件
/// API log middleware
async fn api_log_middleware(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use std::time::Instant;

    let start = Instant::now();
    let method = request.method().as_str().to_string();
    let path = request.uri().path().to_string();

    // 获取客户端 IP
    let client_ip = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // 执行请求
    let response = next.run(request).await;

    // 计算耗时
    let duration = start.elapsed();
    let duration_ms = duration.as_millis() as u64;
    let status = response.status().as_u16();

    // 写入日志文件
    logging::write_api_log(&method, &path, status, duration_ms, &client_ip);

    response
}

/// 健康检查处理器
/// Health check handler
async fn health_check() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() {
    // 初始化日志系统
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api_demo=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting API server...");

    // 获取配置
    let (host, port, database_url, log_dir) = get_config();

    // 设置日志目录
    logging::set_log_dir(&log_dir);

    // 确保 logs 目录存在
    let logs_path = std::path::Path::new(&log_dir);
    if !logs_path.exists() {
        std::fs::create_dir_all(logs_path).ok();
    }

    // 初始化日志目录
    let _ = logging::init_log_dir();

    tracing::info!("Database URL: {}", database_url);
    tracing::info!("Log directory: {}", log_dir);

    // 初始化数据库
    let pool = match init_database(&database_url) {
        Ok(pool) => {
            tracing::info!("Database initialized successfully");
            pool
        }
        Err(e) => {
            tracing::error!("Failed to initialize database: {}", e);
            std::process::exit(1);
        }
    };

    // 创建路由
    let app = create_router(pool);

    // 监听地址
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Server listening on http://{}:{}", host, port);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
