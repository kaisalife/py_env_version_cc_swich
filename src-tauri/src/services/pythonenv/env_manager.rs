//! Python 项目 .env 文件管理
//!
//! 提供扫描、读取、写入 .env 文件的功能

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use crate::error::AppError;

/// 扫描项目目录下所有 .env 文件
///
/// # 参数
/// - `project_path`: 项目根目录的绝对路径
///
/// # 返回值
/// 相对于项目根目录的 .env 文件路径列表
///
/// # 示例
/// ```
/// let files = scan_env_files(Path::new("/home/user/myproject"))?;
/// // 返回: [".env", "backend/.env", "frontend/.env.local"]
/// ```
pub fn scan_env_files(project_path: &Path) -> Result<Vec<String>, AppError> {
    let mut env_files = Vec::new();

    // 递归遍历目录
    scan_env_files_recursive(project_path, project_path, &mut env_files)?;

    // 按路径排序，保证输出稳定
    env_files.sort();

    Ok(env_files)
}

/// 递归扫描辅助函数
fn scan_env_files_recursive(
    root: &Path,          // 项目根目录
    current: &Path,       // 当前遍历的目录
    env_files: &mut Vec<String>,
) -> Result<(), AppError> {
    // 读取当前目录
    let entries = fs::read_dir(current)
        .map_err(|e| AppError::IoContext {
            context: format!("Failed to read directory {:?}", current),
            source: e,
        })?;

    for entry in entries {
        let entry = entry.map_err(|e| AppError::IoContext {
            context: "Failed to read directory entry".to_string(),
            source: e,
        })?;
        let path = entry.path();

        // 跳过隐藏目录（以 . 开头，但 .env 文件除外）
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if path.is_dir() {
            // 跳过 node_modules, .git, venv 等目录
            if should_skip_dir(file_name) {
                continue;
            }
            // 递归进入子目录
            scan_env_files_recursive(root, &path, env_files)?;
        } else if path.is_file() {
            // 检查是否是 .env 文件
            // 匹配: .env, .env.local, .env.development, .env.production.local
            if is_env_file(file_name) {
                // 转换为相对路径
                let relative = path.strip_prefix(root)
                    .map_err(|e| AppError::Config(format!("Path prefix error: {}", e)))?;
                env_files.push(relative.to_string_lossy().to_string());
            }
        }
    }

    Ok(())
}

/// 判断是否应该跳过该目录
fn should_skip_dir(name: &str) -> bool {
    matches!(name,
        "node_modules" | "venv" | ".venv" | ".git" | ".svn" |
        "__pycache__" | "dist" | "build" | "target" | ".idea" | ".vscode"
    )
}

/// 判断是否是 .env 文件
///
/// 匹配模式:
/// - .env
/// - .env.local
/// - .env.development
/// - .env.production
/// - .env.development.local
/// - .env.production.local
fn is_env_file(name: &str) -> bool {
    name == ".env" || name.starts_with(".env.")
}

/// 读取 .env 文件内容
///
/// # 返回值
/// 键值对 HashMap，不包含注释和空行
pub fn read_env_file(path: &Path) -> Result<HashMap<String, String>, AppError> {
    let mut result = HashMap::new();

    // 检查文件是否存在
    if !path.exists() {
        return Ok(result);
    }

    let file = fs::File::open(path)
        .map_err(|e| AppError::io(path, e))?;

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.map_err(|e| AppError::IoContext {
            context: "Failed to read line".to_string(),
            source: e,
        })?;

        // 跳过空行和注释
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // 解析 KEY=VALUE
        if let Some((key, value)) = parse_env_line(trimmed) {
            result.insert(key, value);
        }
    }

    Ok(result)
}

/// 解析单行 .env 内容
///
/// 支持格式:
/// - KEY=value
/// - KEY="value with spaces"
/// - KEY='value with spaces'
/// - KEY=value # comment
fn parse_env_line(line: &str) -> Option<(String, String)> {
    // 找到第一个等号
    let eq_pos = line.find('=')?;
    let key = line[..eq_pos].trim().to_string();
    let mut value = line[eq_pos + 1..].trim();

    // 移除行尾注释
    if let Some(comment_pos) = value.find(" #") {
        value = &value[..comment_pos];
    }

    // 移除引号
    if (value.starts_with('"') && value.ends_with('"')) ||
       (value.starts_with('\'') && value.ends_with('\'')) {
        value = &value[1..value.len()-1];
    }

    Some((key, value.to_string()))
}

/// 格式化 .env 值，始终添加双引号
///
/// 规则:
/// - 所有值都加双引号
/// - 内部双引号转义
fn format_env_value(value: &str) -> String {
    if value.is_empty() {
        return "\"\"".to_string();
    }

    // 转义内部双引号和反斜杠
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", escaped)
}

/// 写入字段到 .env 文件
///
/// 特点:
/// - 只修改指定字段，保留其他内容
/// - 不存在的字段会追加到文件末尾
/// - 保留注释和空行
/// - 值会自动添加引号（如需要）
///
/// # 参数
/// - `path`: .env 文件路径
/// - `fields`: 要写入的字段
pub fn write_env_fields(path: &Path, fields: &HashMap<String, String>) -> Result<(), AppError> {
    // 如果文件不存在，创建新文件
    if !path.exists() {
        // 确保父目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::IoContext {
                    context: format!("Failed to create directory {:?}", parent),
                    source: e,
                })?;
        }

        // 写入所有字段
        let mut content = String::new();
        for (key, value) in fields {
            content.push_str(&format!("{}={}\n", key, format_env_value(value)));
        }

        fs::write(path, content)
            .map_err(|e| AppError::io(path, e))?;

        return Ok(());
    }

    // 读取现有内容
    let content = fs::read_to_string(path)
        .map_err(|e| AppError::io(path, e))?;

    // 逐行处理
    let mut new_lines = Vec::new();
    let mut fields_to_add = fields.clone();

    for line in content.lines() {
        let trimmed = line.trim();

        // 保留空行和注释
        if trimmed.is_empty() || trimmed.starts_with('#') {
            new_lines.push(line.to_string());
            continue;
        }

        // 检查是否需要修改
        if let Some(eq_pos) = trimmed.find('=') {
            let key = trimmed[..eq_pos].trim();

            if let Some(new_value) = fields_to_add.remove(key) {
                // 替换现有行
                new_lines.push(format!("{}={}", key, format_env_value(&new_value)));
            } else {
                // 保持原样
                new_lines.push(line.to_string());
            }
        } else {
            new_lines.push(line.to_string());
        }
    }

    // 追加新字段
    for (key, value) in fields_to_add {
        new_lines.push(format!("{}={}", key, format_env_value(&value)));
    }

    // 写入文件（原子操作：先写临时文件，再重命名）
    let temp_path = path.with_extension("env.tmp");

    {
        let mut file = fs::File::create(&temp_path)
            .map_err(|e| AppError::IoContext {
                context: "Failed to create temp file".to_string(),
                source: e,
            })?;

        for line in &new_lines {
            writeln!(file, "{}", line)
                .map_err(|e| AppError::IoContext {
                    context: "Failed to write to temp file".to_string(),
                    source: e,
                })?;
        }
    }

    // 原子重命名
    fs::rename(&temp_path, path)
        .map_err(|e| AppError::IoContext {
            context: format!("Failed to rename temp file to {:?}", path),
            source: e,
        })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_env_line() {
        assert_eq!(parse_env_line("KEY=value"), Some(("KEY".to_string(), "value".to_string())));
        assert_eq!(parse_env_line("KEY=value # comment"), Some(("KEY".to_string(), "value".to_string())));
        assert_eq!(parse_env_line("KEY=\"value with spaces\""), Some(("KEY".to_string(), "value with spaces".to_string())));
        assert_eq!(parse_env_line("# comment"), None);
        assert_eq!(parse_env_line(""), None);
    }

    #[test]
    fn test_is_env_file() {
        assert!(is_env_file(".env"));
        assert!(is_env_file(".env.local"));
        assert!(is_env_file(".env.development"));
        assert!(is_env_file(".env.production.local"));
        assert!(!is_env_file("env"));
        assert!(!is_env_file(".environment"));
    }

    #[test]
    fn test_format_env_value() {
        // 所有值都加引号
        assert_eq!(format_env_value("simple"), "\"simple\"");
        assert_eq!(format_env_value("value123"), "\"value123\"");
        assert_eq!(format_env_value("hello world"), "\"hello world\"");
        assert_eq!(format_env_value("$VAR"), "\"$VAR\"");

        // 空值
        assert_eq!(format_env_value(""), "\"\"");

        // 包含引号需要转义
        assert_eq!(format_env_value("say \"hi\""), "\"say \\\"hi\\\"\"");
    }

    #[test]
    fn test_format_env_value_url() {
        // URL 加引号
        assert_eq!(
            format_env_value("https://api.example.com/v1"),
            "\"https://api.example.com/v1\""
        );
    }
}
