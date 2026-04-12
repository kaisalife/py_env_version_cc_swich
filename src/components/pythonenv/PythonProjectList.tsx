import React, { useEffect, useState, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { FolderOpen, Plus } from "lucide-react";
import { toast } from "sonner";
import { listPythonProjects, deletePythonProject } from "@/lib/api/pythonenv";
import type { PythonProject } from "@/types";
import PythonProjectCard from "./PythonProjectCard";
import PythonProjectForm from "./PythonProjectForm";
import { ConfirmDialog } from "../ConfirmDialog";
import { Button } from "../ui/button";

interface PythonProjectListProps {
  onOpenChange?: (open: boolean) => void;
}

export interface PythonProjectListHandle {
  openAdd: () => void;
}

const PythonProjectList = React.forwardRef<
  PythonProjectListHandle,
  PythonProjectListProps
>(({ }, ref) => {
  const { t } = useTranslation();
  const [projects, setProjects] = useState<PythonProject[]>([]);
  const [loading, setLoading] = useState(true);
  const [isFormOpen, setIsFormOpen] = useState(false);
  const [editingProject, setEditingProject] = useState<PythonProject | null>(
    null,
  );
  const [confirmDialog, setConfirmDialog] = useState<{
    isOpen: boolean;
    projectId: string;
    projectName: string;
  } | null>(null);

  const loadProjects = useCallback(async () => {
    try {
      setLoading(true);
      const data = await listPythonProjects();
      setProjects(data);
    } catch (error) {
      console.error("Failed to load Python projects:", error);
      toast.error(t("pythonenv.loadFailed"));
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    loadProjects();
  }, [loadProjects]);

  const handleAdd = () => {
    setEditingProject(null);
    setIsFormOpen(true);
  };

  React.useImperativeHandle(ref, () => ({
    openAdd: handleAdd,
  }));

  const handleEdit = (project: PythonProject) => {
    setEditingProject(project);
    setIsFormOpen(true);
  };

  const handleDelete = (project: PythonProject) => {
    setConfirmDialog({
      isOpen: true,
      projectId: project.id,
      projectName: project.name,
    });
  };

  const confirmDelete = async () => {
    if (!confirmDialog) return;
    try {
      await deletePythonProject(confirmDialog.projectId);
      toast.success(t("pythonenv.deleteSuccess"));
      loadProjects();
    } catch (error) {
      console.error("Failed to delete project:", error);
      toast.error(t("pythonenv.deleteFailed"));
    } finally {
      setConfirmDialog(null);
    }
  };

  const handleFormClose = () => {
    setIsFormOpen(false);
    setEditingProject(null);
  };

  const handleFormSuccess = () => {
    handleFormClose();
    loadProjects();
  };

  return (
    <div className="flex flex-col flex-1 min-h-0 px-6">
      <div className="flex-shrink-0 py-4 glass rounded-xl border border-white/10 mb-4 px-6">
        <div className="flex items-center justify-between">
          <div className="text-sm text-muted-foreground">
            {t("pythonenv.projectCount", { count: projects.length })}
          </div>
          <Button
            variant="outline"
            size="sm"
            onClick={handleAdd}
            className="gap-2"
          >
            <Plus className="w-4 h-4" />
            {t("pythonenv.addProject")}
          </Button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto pb-16">
        {loading ? (
          <div className="text-center py-12 text-muted-foreground">
            {t("pythonenv.loading")}
          </div>
        ) : projects.length === 0 ? (
          <div className="text-center py-12">
            <div className="w-16 h-16 mx-auto mb-4 bg-muted rounded-full flex items-center justify-center">
              <FolderOpen size={24} className="text-muted-foreground" />
            </div>
            <h3 className="text-lg font-medium text-foreground mb-2">
              {t("pythonenv.empty")}
            </h3>
            <p className="text-muted-foreground text-sm mb-4">
              {t("pythonenv.emptyDescription")}
            </p>
            <Button onClick={handleAdd} className="gap-2">
              <Plus className="w-4 h-4" />
              {t("pythonenv.addProject")}
            </Button>
          </div>
        ) : (
          <div className="space-y-3">
            {projects.map((project) => (
              <PythonProjectCard
                key={project.id}
                project={project}
                onEdit={handleEdit}
                onDelete={handleDelete}
                onSyncSuccess={loadProjects}
                onSetCurrent={loadProjects}
              />
            ))}
          </div>
        )}
      </div>

      {isFormOpen && (
        <PythonProjectForm
          project={editingProject}
          onClose={handleFormClose}
          onSuccess={handleFormSuccess}
        />
      )}

      <ConfirmDialog
        isOpen={confirmDialog?.isOpen || false}
        title={t("pythonenv.confirmDelete")}
        message={t("pythonenv.confirmDeleteMessage", {
          name: confirmDialog?.projectName || "",
        })}
        onConfirm={confirmDelete}
        onCancel={() => setConfirmDialog(null)}
      />
    </div>
  );
});

export default PythonProjectList;
