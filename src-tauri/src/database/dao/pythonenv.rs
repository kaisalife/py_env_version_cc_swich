//! Python Env 项目管理 DAO
//!
//! 管理 Python 项目的 .env 文件配置

use crate::database::{lock_conn, Database};
use crate::error::AppError;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 字段映射配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FieldMapping {
    pub url: Option<String>,
    pub api_key: Option<String>,
    pub model_name: Option<String>,
}

/// Python 项目配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonProject {
    pub id: String,
    pub name: String,
    pub path: String,
    pub env_files: Vec<String>,
    pub field_mapping: FieldMapping,
    pub values: HashMap<String, String>,
    #[serde(default)]
    pub is_current: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Database {
    /// 获取所有 Python 项目
    pub fn get_all_python_projects(&self) -> Result<Vec<PythonProject>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, name, path, env_files, field_mapping, \"values\", is_current, created_at, updated_at
                 FROM python_projects
                 ORDER BY created_at ASC",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        let project_iter = stmt
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let name: String = row.get(1)?;
                let path: String = row.get(2)?;
                let env_files_str: String = row.get(3)?;
                let field_mapping_str: String = row.get(4)?;
                let values_str: String = row.get(5)?;
                let is_current: i32 = row.get(6)?;
                let created_at: i64 = row.get(7)?;
                let updated_at: i64 = row.get(8)?;

                let env_files: Vec<String> =
                    serde_json::from_str(&env_files_str).unwrap_or_default();
                let field_mapping: FieldMapping =
                    serde_json::from_str(&field_mapping_str).unwrap_or_default();
                let values: HashMap<String, String> =
                    serde_json::from_str(&values_str).unwrap_or_default();

                Ok(PythonProject {
                    id,
                    name,
                    path,
                    env_files,
                    field_mapping,
                    values,
                    is_current: is_current != 0,
                    created_at,
                    updated_at,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut projects = Vec::new();
        for project_res in project_iter {
            let project = project_res.map_err(|e| AppError::Database(e.to_string()))?;
            projects.push(project);
        }

        Ok(projects)
    }

    /// 根据 ID 获取单个项目
    pub fn get_python_project(&self, id: &str) -> Result<Option<PythonProject>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, name, path, env_files, field_mapping, \"values\", is_current, created_at, updated_at
             FROM python_projects
             WHERE id = ?1",
            params![id],
            |row| {
                let id: String = row.get(0)?;
                let name: String = row.get(1)?;
                let path: String = row.get(2)?;
                let env_files_str: String = row.get(3)?;
                let field_mapping_str: String = row.get(4)?;
                let values_str: String = row.get(5)?;
                let is_current: i32 = row.get(6)?;
                let created_at: i64 = row.get(7)?;
                let updated_at: i64 = row.get(8)?;

                let env_files: Vec<String> =
                    serde_json::from_str(&env_files_str).unwrap_or_default();
                let field_mapping: FieldMapping =
                    serde_json::from_str(&field_mapping_str).unwrap_or_default();
                let values: HashMap<String, String> =
                    serde_json::from_str(&values_str).unwrap_or_default();

                Ok(PythonProject {
                    id,
                    name,
                    path,
                    env_files,
                    field_mapping,
                    values,
                    is_current: is_current != 0,
                    created_at,
                    updated_at,
                })
            },
        );

        match result {
            Ok(project) => Ok(Some(project)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    /// 根据路径获取项目
    pub fn get_python_project_by_path(
        &self,
        path: &str,
    ) -> Result<Option<PythonProject>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, name, path, env_files, field_mapping, \"values\", is_current, created_at, updated_at
             FROM python_projects
             WHERE path = ?1",
            params![path],
            |row| {
                let id: String = row.get(0)?;
                let name: String = row.get(1)?;
                let path: String = row.get(2)?;
                let env_files_str: String = row.get(3)?;
                let field_mapping_str: String = row.get(4)?;
                let values_str: String = row.get(5)?;
                let is_current: i32 = row.get(6)?;
                let created_at: i64 = row.get(7)?;
                let updated_at: i64 = row.get(8)?;

                let env_files: Vec<String> =
                    serde_json::from_str(&env_files_str).unwrap_or_default();
                let field_mapping: FieldMapping =
                    serde_json::from_str(&field_mapping_str).unwrap_or_default();
                let values: HashMap<String, String> =
                    serde_json::from_str(&values_str).unwrap_or_default();

                Ok(PythonProject {
                    id,
                    name,
                    path,
                    env_files,
                    field_mapping,
                    values,
                    is_current: is_current != 0,
                    created_at,
                    updated_at,
                })
            },
        );

        match result {
            Ok(project) => Ok(Some(project)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    /// 插入新项目
    pub fn insert_python_project(&self, project: &PythonProject) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO python_projects (
                id, name, path, env_files, field_mapping, \"values\", is_current, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                project.id,
                project.name,
                project.path,
                serde_json::to_string(&project.env_files)
                    .map_err(|e| AppError::Database(format!("Failed to serialize env_files: {e}")))?,
                serde_json::to_string(&project.field_mapping)
                    .map_err(|e| AppError::Database(format!("Failed to serialize field_mapping: {e}")))?,
                serde_json::to_string(&project.values)
                    .map_err(|e| AppError::Database(format!("Failed to serialize values: {e}")))?,
                if project.is_current { 1 } else { 0 },
                project.created_at,
                project.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    /// 更新项目
    pub fn update_python_project(&self, project: &PythonProject) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        let rows_affected = conn
            .execute(
                "UPDATE python_projects SET
                    name = ?1,
                    path = ?2,
                    env_files = ?3,
                    field_mapping = ?4,
                    \"values\" = ?5,
                    is_current = ?6,
                    updated_at = ?7
                WHERE id = ?8",
                params![
                    project.name,
                    project.path,
                    serde_json::to_string(&project.env_files)
                        .map_err(|e| AppError::Database(format!("Failed to serialize env_files: {e}")))?,
                    serde_json::to_string(&project.field_mapping)
                        .map_err(|e| AppError::Database(format!("Failed to serialize field_mapping: {e}")))?,
                    serde_json::to_string(&project.values)
                        .map_err(|e| AppError::Database(format!("Failed to serialize values: {e}")))?,
                    if project.is_current { 1 } else { 0 },
                    project.updated_at,
                    project.id,
                ],
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        if rows_affected == 0 {
            return Err(AppError::Database(format!(
                "Project not found: {}",
                project.id
            )));
        }

        Ok(())
    }

    /// 设置当前项目（会先清除其他项目的 current 状态）
    pub fn set_current_python_project(&self, id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);

        // 先清除所有项目的 current 状态
        conn.execute("UPDATE python_projects SET is_current = 0", [])
            .map_err(|e| AppError::Database(e.to_string()))?;

        // 设置指定项目为 current
        let rows_affected = conn
            .execute(
                "UPDATE python_projects SET is_current = 1 WHERE id = ?1",
                params![id],
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        if rows_affected == 0 {
            return Err(AppError::Database(format!(
                "Project not found: {}",
                id
            )));
        }

        Ok(())
    }

    /// 删除项目
    pub fn delete_python_project(&self, id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute("DELETE FROM python_projects WHERE id = ?1", params![id])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
