import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { Folder, Pencil, Trash2, RefreshCw, ChevronDown, ChevronUp, Play, CheckCircle } from "lucide-react";
import { toast } from "sonner";
import { syncToEnvFiles, setCurrentPythonProject } from "@/lib/api/pythonenv";
import type { PythonProject } from "@/types";
import { Button } from "../ui/button";
import { Checkbox } from "../ui/checkbox";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";

interface PythonProjectCardProps {
  project: PythonProject;
  onEdit: (project: PythonProject) => void;
  onDelete: (project: PythonProject) => void;
  onSyncSuccess: () => void;
  onSetCurrent?: () => void;
}

const PythonProjectCard: React.FC<PythonProjectCardProps> = ({
  project,
  onEdit,
  onDelete,
  onSyncSuccess,
  onSetCurrent,
}) => {
  const { t } = useTranslation();
  const [expanded, setExpanded] = useState(false);
  const [selectedFiles, setSelectedFiles] = useState<string[]>([]);
  const [syncing, setSyncing] = useState(false);
  const [settingCurrent, setSettingCurrent] = useState(false);

  const handleSelectAll = () => {
    if (selectedFiles.length === project.envFiles.length) {
      setSelectedFiles([]);
    } else {
      setSelectedFiles([...project.envFiles]);
    }
  };

  const handleToggleFile = (file: string) => {
    setSelectedFiles((prev) =>
      prev.includes(file) ? prev.filter((f) => f !== file) : [...prev, file],
    );
  };

  const handleSync = async () => {
    if (selectedFiles.length === 0) {
      toast.warning(t("pythonenv.selectFiles"));
      return;
    }

    setSyncing(true);
    try {
      await syncToEnvFiles(project.id, selectedFiles);
      toast.success(
        t("pythonenv.syncSuccess", { count: selectedFiles.length }),
      );
      onSyncSuccess();
    } catch (error) {
      console.error("Failed to sync:", error);
      toast.error(t("pythonenv.syncFailed"));
    } finally {
      setSyncing(false);
    }
  };

  const hasValues =
    project.values.url || project.values.apiKey || project.values.modelName;

  const handleSetCurrent = async () => {
    setSettingCurrent(true);
    try {
      await setCurrentPythonProject(project.id);
      toast.success(t("pythonenv.setCurrentSuccess"));
      onSetCurrent?.();
    } catch (error) {
      console.error("Failed to set current project:", error);
      toast.error(t("pythonenv.setCurrentFailed"));
    } finally {
      setSettingCurrent(false);
    }
  };

  return (
    <Card className={`glass ${project.isCurrent ? "ring-2 ring-primary" : ""}`}>
      <CardHeader className="pb-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 rounded-lg bg-orange-500/10 flex items-center justify-center">
              {project.isCurrent ? (
                <CheckCircle className="w-5 h-5 text-primary" />
              ) : (
                <Folder className="w-5 h-5 text-orange-500" />
              )}
            </div>
            <div>
              <div className="flex items-center gap-2">
                <CardTitle className="text-base">{project.name}</CardTitle>
                {project.isCurrent && (
                  <span className="text-xs px-2 py-0.5 rounded-full bg-primary/10 text-primary">
                    {t("pythonenv.current")}
                  </span>
                )}
              </div>
              <p className="text-xs text-muted-foreground truncate max-w-xs">
                {project.path}
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            {!project.isCurrent && (
              <Button
                variant="outline"
                size="sm"
                onClick={handleSetCurrent}
                disabled={settingCurrent}
                className="gap-1"
                title={t("pythonenv.setAsCurrent")}
              >
                <Play className="w-3 h-3" />
                {t("pythonenv.launch")}
              </Button>
            )}
            <Button
              variant="ghost"
              size="icon"
              onClick={() => onEdit(project)}
              title={t("common.edit")}
            >
              <Pencil className="w-4 h-4" />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              onClick={() => onDelete(project)}
              title={t("common.delete")}
            >
              <Trash2 className="w-4 h-4 text-destructive" />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              onClick={() => setExpanded(!expanded)}
            >
              {expanded ? (
                <ChevronUp className="w-4 h-4" />
              ) : (
                <ChevronDown className="w-4 h-4" />
              )}
            </Button>
          </div>
        </div>
      </CardHeader>

      {expanded && (
        <CardContent className="pt-0">
          <div className="space-y-4">
            {/* 字段映射 */}
            <div>
              <h4 className="text-sm font-medium mb-2">
                {t("pythonenv.fieldMapping")}
              </h4>
              <div className="grid grid-cols-3 gap-2 text-xs">
                <div className="p-2 rounded bg-muted/50">
                  <span className="text-muted-foreground">URL:</span>{" "}
                  <span className="font-mono">
                    {project.fieldMapping.url || "-"}
                  </span>
                </div>
                <div className="p-2 rounded bg-muted/50">
                  <span className="text-muted-foreground">API Key:</span>{" "}
                  <span className="font-mono">
                    {project.fieldMapping.apiKey || "-"}
                  </span>
                </div>
                <div className="p-2 rounded bg-muted/50">
                  <span className="text-muted-foreground">Model:</span>{" "}
                  <span className="font-mono">
                    {project.fieldMapping.modelName || "-"}
                  </span>
                </div>
              </div>
            </div>

            {/* 当前值 */}
            {hasValues && (
              <div>
                <h4 className="text-sm font-medium mb-2">
                  {t("pythonenv.currentValues")}
                </h4>
                <div className="space-y-1 text-xs">
                  {project.values.url && (
                    <div className="flex gap-2">
                      <span className="text-muted-foreground w-16">URL:</span>
                      <span className="font-mono truncate">{project.values.url}</span>
                    </div>
                  )}
                  {project.values.apiKey && (
                    <div className="flex gap-2">
                      <span className="text-muted-foreground w-16">API Key:</span>
                      <span className="font-mono">
                        {project.values.apiKey.substring(0, 8)}...
                      </span>
                    </div>
                  )}
                  {project.values.modelName && (
                    <div className="flex gap-2">
                      <span className="text-muted-foreground w-16">Model:</span>
                      <span className="font-mono">{project.values.modelName}</span>
                    </div>
                  )}
                </div>
              </div>
            )}

            {/* .env 文件选择 */}
            <div>
              <div className="flex items-center justify-between mb-2">
                <h4 className="text-sm font-medium">
                  {t("pythonenv.envFiles")}
                </h4>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={handleSelectAll}
                  className="text-xs h-auto py-1"
                >
                  {selectedFiles.length === project.envFiles.length
                    ? t("pythonenv.deselectAll")
                    : t("pythonenv.selectAll")}
                </Button>
              </div>
              <div className="space-y-1 max-h-32 overflow-y-auto">
                {project.envFiles.map((file) => (
                  <label
                    key={file}
                    className="flex items-center gap-2 p-2 rounded hover:bg-muted/50 cursor-pointer"
                  >
                    <Checkbox
                      checked={selectedFiles.includes(file)}
                      onCheckedChange={() => handleToggleFile(file)}
                    />
                    <span className="text-sm font-mono">{file}</span>
                  </label>
                ))}
              </div>
            </div>

            {/* 同步按钮 */}
            <div className="flex justify-end pt-2">
              <Button
                onClick={handleSync}
                disabled={syncing || selectedFiles.length === 0}
                className="gap-2"
              >
                <RefreshCw
                  className={`w-4 h-4 ${syncing ? "animate-spin" : ""}`}
                />
                {syncing
                  ? t("pythonenv.syncing")
                  : t("pythonenv.syncSelected", {
                      count: selectedFiles.length,
                    })}
              </Button>
            </div>
          </div>
        </CardContent>
      )}
    </Card>
  );
};

export default PythonProjectCard;
