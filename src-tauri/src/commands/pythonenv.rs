use std::collections::HashMap;
use std::path::PathBuf;

use tauri::State;

use crate::database::PythonProject;
use crate::store::AppState;
use crate::services::pythonenv::{scan_env_files, read_env_file, write_env_fields};

// ============ 项目 CRUD 命令 ============

/// 获取所有 Python 项目
#[tauri::command]
pub async fn list_python_projects(
    state: State<'_, AppState>,
) -> Result<Vec<PythonProject>, String> {
    state.db.get_all_python_projects()
        .map_err(|e| e.to_string())
}

/// 获取单个项目
#[tauri::command]
pub async fn get_python_project(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<PythonProject>, String> {
    state.db.get_python_project(&id)
        .map_err(|e| e.to_string())
}

/// 添加项目
///
/// 流程:
/// 1. 验证路径存在
/// 2. 扫描 .env 文件
/// 3. 保存到数据库
#[tauri::command]
pub async fn add_python_project(
    state: State<'_, AppState>,
    mut project: PythonProject,
) -> Result<(), String> {
    // 1. 验证路径
    let path = PathBuf::from(&project.path);
    if !path.exists() {
        return Err(format!("Path does not exist: {}", project.path));
    }
    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", project.path));
    }

    // 2. 检查是否已存在
    if state.db.get_python_project_by_path(&project.path)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err(format!("Project already exists: {}", project.path));
    }

    // 3. 扫描 .env 文件
    project.env_files = scan_env_files(&path)
        .map_err(|e| e.to_string())?;

    // 4. 设置时间戳
    let now = chrono::Utc::now().timestamp_millis();
    project.created_at = now;
    project.updated_at = now;

    // 5. 保存
    state.db.insert_python_project(&project)
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// 更新项目
#[tauri::command]
pub async fn update_python_project(
    state: State<'_, AppState>,
    mut project: PythonProject,
) -> Result<(), String> {
    // 更新时间戳
    project.updated_at = chrono::Utc::now().timestamp_millis();

    state.db.update_python_project(&project)
        .map_err(|e| e.to_string())
}

/// 删除项目
#[tauri::command]
pub async fn delete_python_project(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.db.delete_python_project(&id)
        .map_err(|e| e.to_string())
}

/// 设置当前项目
#[tauri::command]
pub async fn set_current_python_project(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.db.set_current_python_project(&id)
        .map_err(|e| e.to_string())
}

// ============ .env 文件操作命令 ============

/// 扫描目录下的 .env 文件
///
/// 前端可以在添加项目前预览有哪些 .env 文件
#[tauri::command]
pub async fn scan_project_env_files(
    path: String,
) -> Result<Vec<String>, String> {
    let project_path = PathBuf::from(&path);

    if !project_path.exists() {
        return Err(format!("Path does not exist: {}", path));
    }

    scan_env_files(&project_path)
        .map_err(|e| e.to_string())
}

/// 读取单个 .env 文件内容
#[tauri::command]
pub async fn read_project_env_file(
    path: String,
) -> Result<HashMap<String, String>, String> {
    let env_path = PathBuf::from(&path);

    read_env_file(&env_path)
        .map_err(|e| e.to_string())
}

/// 同步值到选中的 .env 文件
///
/// 核心功能：将配置的值批量写入多个 .env 文件
#[tauri::command]
pub async fn sync_to_env_files(
    state: State<'_, AppState>,
    project_id: String,
    selected_files: Vec<String>,
) -> Result<(), String> {
    // 1. 获取项目信息
    let project = state.db.get_python_project(&project_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Project not found: {}", project_id))?;

    // 2. 构建要写入的字段
    let mut fields: HashMap<String, String> = HashMap::new();

    // 根据 field_mapping 转换
    // 注意：前端使用 camelCase 键名 (url, apiKey, modelName)
    if let Some(ref url_field) = project.field_mapping.url {
        if let Some(url_value) = project.values.get("url") {
            fields.insert(url_field.clone(), url_value.clone());
        }
    }

    if let Some(ref api_key_field) = project.field_mapping.api_key {
        if let Some(api_key_value) = project.values.get("apiKey") {
            fields.insert(api_key_field.clone(), api_key_value.clone());
        }
    }

    if let Some(ref model_field) = project.field_mapping.model_name {
        if let Some(model_value) = project.values.get("modelName") {
            fields.insert(model_field.clone(), model_value.clone());
        }
    }

    // 3. 写入每个选中的文件
    let project_path = PathBuf::from(&project.path);

    for relative_path in selected_files {
        let env_path = project_path.join(&relative_path);

        write_env_fields(&env_path, &fields)
            .map_err(|e| format!("Failed to write {}: {}", relative_path, e))?;
    }

    Ok(())
}