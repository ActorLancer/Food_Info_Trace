use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use std::fmt;
use sqlx::Error as SqlxError;

use regex::Regex;

fn extract_mysql_conflict_info(message: &str) -> Option<String> {
    // MySQL 错误消息格式：Duplicate entry 'xxx' for key 'table.field'
    let re = Regex::new(r"Duplicate entry '(.+)' for key '([^']+)'").ok()?;
    re.captures(message).map(|caps| {
        // 这里的 caps[2] 可能是 'us ers.email' 或 'email'
        format!("字段 {} 的值 {} 已存在", &caps[2], &caps[1])
    })
}

// 统一错误类型
#[derive(Debug)]
pub enum AppError {
    DatabaseError(SqlxError),   // 数据库操作失败
    NotFound(String),       // 查找不到某个商品时，例如 Product with ID not found
    InvalidInput(String),   // 前端传来的数据格式不对，例如 Metadata format is invalid
    Conflict(String),       // 插入重复主键，例如 Product ID X already exists
    InternalError(String),  // 代码逻辑异常或未知错误，通用内部错误
    // 可以根据需要添加更多错误变体，例如：
    // SerializationError(serde_json::Error),
    // Unauthorized,
    // Forbidden,
}

// 为自定义错误类型实现 std::fmt::Display，用于错误消息的文本表示
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AppError::NotFound(msg) => write!(f, "Not Found: {}", msg),
            AppError::InvalidInput(msg) => write!(f, "Invalid Input: {}", msg),
            AppError::Conflict(msg) => write!(f, "Conflict: {}", msg),
            AppError::InternalError(msg) => write!(f, "Internal Server Error: {}", msg),
        }
    }
}

// 为自定义错误类型实现 std::error::Error trait，使其成为一个标准的 Rust 错误
impl std::error::Error for AppError {
    // 返回导致当前错误的“错误源”（即底层错误）
    // 实现错误链（error chaining），返回原始的错误库错误
    // 返回 None，表示没有底层错误
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::DatabaseError(e) => Some(e),  // 将稍微底层的 sqlx::Error 作为 source
            _ => None,  // 其他错误类型目前没有底层 source
        }
    }
}

// KEY: 为 AppError 实现 Actix Web 的 ResponseError trait
// 将自定义错误转换为 HTTP 响应（自定义响应内容和状态码）
impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            AppError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR, // 默认数据库错误为 500
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            AppError::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Conflict(_) => StatusCode::CONFLICT,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let status_code = self.status_code();

        // 直接构建 HttpResponse
        HttpResponse::build(status_code).json(crate::models::GenericResponse {
            status: "error".to_string(),
            // 对于客户端，我们可能只想显示一个通用的消息，而不是 Display trait 生成的详细消息
            // message: self.client_message(), // 可以为 AppError 实现一个 client_message() 方法
            message: match self { // 更友好的客户端消息
                AppError::DatabaseError(_) => "数据库操作失败。".to_string(),
                AppError::NotFound(m) => m.clone(),
                AppError::InvalidInput(m) => m.clone(),
                AppError::Conflict(m) => m.clone(),
                AppError::InternalError(m) => m.clone(),
            },
        })
    }
}

// 实现从 sqlx::Error 到 AppError 的转换，方便在 db 层使用 `?` 操作符
impl From<SqlxError> for AppError {
    fn from(err: SqlxError) -> Self {
        // 在这里，我们可以根据 sqlx::Error 的具体类型来映射到更具体的 AppError 变体
        match &err {
            SqlxError::RowNotFound => AppError::NotFound("请求的记录未找到。".to_string()),
            SqlxError::Database(db_err) if db_err.is_unique_violation() => {
                // 注意：这里可能需要更具体的错误信息，比如哪个字段冲突了
                // 但从 From trait 内部很难获取上下文，所以通常返回一个通用的冲突错误
                let message = db_err.message();
                let conflict_info =extract_mysql_conflict_info(message)
                    .unwrap_or_else(|| "记录已存在或违反唯一约束".to_string());
                AppError::Conflict(conflict_info)
            }
            // 可以添加更多对特定数据库错误的映射
            _ => AppError::DatabaseError(err), // 其他数据库错误都归为 AppError::DatabaseError
        }
    }
}

// (可选) 实现从 serde_json::Error 到 AppError 的转换
impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::InvalidInput(format!("JSON 解析或序列化错误: {}", err))
    }
}
