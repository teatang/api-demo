// 日志模块 - 实现 API 调用日志按日期保存
// Logging module - API call logs saved by date

use chrono::Local;
use once_cell::sync::Lazy;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

/// 全局日志目录配置
/// Global log directory configuration
static LOG_DIR: Lazy<Mutex<PathBuf>> = Lazy::new(|| Mutex::new(get_default_log_dir()));

/// 获取默认日志目录路径
/// Get default log directory path
fn get_default_log_dir() -> PathBuf {
    let current_dir = std::env::current_dir().unwrap_or_default();
    current_dir.join("data").join("logs")
}

/// 设置日志目录
/// Set log directory
pub fn set_log_dir(dir: &str) {
    let current_dir = std::env::current_dir().unwrap_or_default();
    let log_dir = if dir.starts_with('/') {
        PathBuf::from(dir)
    } else {
        current_dir.join(dir)
    };
    *LOG_DIR.lock().unwrap() = log_dir;
}

/// 获取日志目录路径
/// Get log directory path
pub fn get_log_dir() -> PathBuf {
    LOG_DIR.lock().unwrap().clone()
}

/// 获取当天的日志文件名
/// Get today's log file name
pub fn get_today_log_file() -> std::path::PathBuf {
    let log_dir = get_log_dir();
    let today = Local::now().format("%Y-%m-%d").to_string();
    log_dir.join(format!("{}.log", today))
}

/// 初始化日志目录
/// Initialize log directory
pub fn init_log_dir() -> Result<(), std::io::Error> {
    let log_dir = get_log_dir();
    if !log_dir.exists() {
        fs::create_dir_all(&log_dir)?;
    }
    Ok(())
}

/// 写入 API 日志（JSON 格式）
/// Write API log in JSON format
/// # Arguments
/// * `method` - HTTP 方法
/// * `path` - 请求路径
/// * `status` - HTTP 状态码
/// * `duration_ms` - 请求耗时（毫秒）
/// * `client_ip` - 客户端 IP
pub fn write_api_log(method: &str, path: &str, status: u16, duration_ms: u64, client_ip: &str) {
    // 确保日志目录存在
    if let Err(e) = init_log_dir() {
        eprintln!("Failed to create log directory: {}", e);
        return;
    }

    let log_file = get_today_log_file();
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // 构建 JSON 格式日志
    let log_entry = json!({
        "timestamp": timestamp,
        "method": method,
        "path": path,
        "status": status,
        "duration_ms": duration_ms,
        "client_ip": client_ip
    });

    // 追加写入日志文件（JSON Lines 格式，每行一个 JSON）
    if let Err(e) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .and_then(|mut file| {
            let json_str = serde_json::to_string(&log_entry).unwrap_or_default();
            writeln!(file, "{}", json_str)
        })
    {
        eprintln!("Failed to write log: {}", e);
    }
}
