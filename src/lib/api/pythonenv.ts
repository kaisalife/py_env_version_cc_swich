import { invoke } from "@tauri-apps/api/core";
import type { PythonProject } from "../../types";

// ============ 项目 CRUD ============

export async function listPythonProjects(): Promise<PythonProject[]> {
  return invoke("list_python_projects");
}

export async function getPythonProject(
  id: string,
): Promise<PythonProject | null> {
  return invoke("get_python_project", { id });
}

export async function addPythonProject(
  project: Omit<PythonProject, "id" | "createdAt" | "updatedAt">,
): Promise<void> {
  return invoke("add_python_project", { project });
}

export async function updatePythonProject(
  project: PythonProject,
): Promise<void> {
  return invoke("update_python_project", { project });
}

export async function deletePythonProject(id: string): Promise<void> {
  return invoke("delete_python_project", { id });
}

export async function setCurrentPythonProject(id: string): Promise<void> {
  return invoke("set_current_python_project", { id });
}

// ============ .env 文件操作 ============

export async function scanProjectEnvFiles(path: string): Promise<string[]> {
  return invoke("scan_project_env_files", { path });
}

export async function readProjectEnvFile(
  path: string,
): Promise<Record<string, string>> {
  return invoke("read_project_env_file", { path });
}

export async function syncToEnvFiles(
  projectId: string,
  selectedFiles: string[],
): Promise<void> {
  return invoke("sync_to_env_files", { projectId, selectedFiles });
}
