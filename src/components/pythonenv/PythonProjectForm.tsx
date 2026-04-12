import React, { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { X } from "lucide-react";
import { addPythonProject, updatePythonProject, scanProjectEnvFiles } from "@/lib/api/pythonenv";
import type { PythonProject, FieldMapping } from "@/types";
import { Button } from "../ui/button";
import { Input } from "../ui/input";
import { Label } from "../ui/label";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";

interface PythonProjectFormProps {
  project: PythonProject | null;
  onClose: () => void;
  onSuccess: () => void;
}

const generateId = () => {
  return `py-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`;
};

const PythonProjectForm: React.FC<PythonProjectFormProps> = ({
  project,
  onClose,
  onSuccess,
}) => {
  const { t } = useTranslation();
  const isEditing = !!project;

  const [name, setName] = useState(project?.name || "");
  const [path, setPath] = useState(project?.path || "");
  const [envFiles, setEnvFiles] = useState<string[]>(project?.envFiles || []);
  const [fieldMapping, setFieldMapping] = useState<FieldMapping>(
    project?.fieldMapping || {
      url: null,
      apiKey: null,
      modelName: null,
    },
  );
  const [values, setValues] = useState<Record<string, string>>(
    project?.values || {},
  );
  const [loading, setLoading] = useState(false);
  const [scanning, setScanning] = useState(false);

  useEffect(() => {
    if (!isEditing && path) {
      scanPath(path);
    }
  }, [path, isEditing]);

  const scanPath = async (targetPath: string) => {
    if (!targetPath) return;
    setScanning(true);
    try {
      const files = await scanProjectEnvFiles(targetPath);
      setEnvFiles(files);
    } catch (error) {
      console.error("Failed to scan:", error);
      toast.error(t("pythonenv.scanFailed"));
    } finally {
      setScanning(false);
    }
  };

  const handlePickDirectory = async () => {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        directory: true,
        multiple: false,
        title: t("pythonenv.selectDirectory"),
      });
      if (selected && typeof selected === "string") {
        setPath(selected);
      }
    } catch (error) {
      console.error("Failed to pick directory:", error);
    }
  };

  const handleFieldMappingChange = (
    field: keyof FieldMapping,
    value: string,
  ) => {
    setFieldMapping((prev) => ({
      ...prev,
      [field]: value || null,
    }));
  };

  const handleValueChange = (key: string, value: string) => {
    setValues((prev) => ({
      ...prev,
      [key]: value,
    }));
  };

  const handleSubmit = async () => {
    if (!name.trim()) {
      toast.error(t("pythonenv.nameRequired"));
      return;
    }
    if (!path.trim()) {
      toast.error(t("pythonenv.pathRequired"));
      return;
    }

    setLoading(true);
    try {
      const projectData: PythonProject = {
        id: project?.id || generateId(),
        name: name.trim(),
        path: path.trim(),
        envFiles,
        fieldMapping,
        values,
        isCurrent: project?.isCurrent || false,
        createdAt: project?.createdAt || Date.now(),
        updatedAt: Date.now(),
      };

      if (isEditing) {
        await updatePythonProject(projectData);
        toast.success(t("pythonenv.updateSuccess"));
      } else {
        await addPythonProject(projectData);
        toast.success(t("pythonenv.addSuccess"));
      }
      onSuccess();
    } catch (error) {
      console.error("Failed to save:", error);
      toast.error(
        isEditing ? t("pythonenv.updateFailed") : t("pythonenv.addFailed"),
      );
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <Card className="w-full max-w-2xl max-h-[90vh] overflow-hidden">
        <CardHeader className="flex flex-row items-center justify-between">
          <CardTitle>
            {isEditing ? t("pythonenv.editProject") : t("pythonenv.addProject")}
          </CardTitle>
          <Button variant="ghost" size="icon" onClick={onClose}>
            <X className="w-4 h-4" />
          </Button>
        </CardHeader>

        <CardContent className="space-y-4 overflow-y-auto max-h-[calc(90vh-80px)]">
          {/* 基本信息 */}
          <div className="space-y-3">
            <div>
              <Label>{t("pythonenv.projectName")}</Label>
              <Input
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder={t("pythonenv.projectNamePlaceholder")}
              />
            </div>

            <div>
              <Label>{t("pythonenv.projectPath")}</Label>
              <div className="flex gap-2">
                <Input
                  value={path}
                  onChange={(e) => setPath(e.target.value)}
                  placeholder={t("pythonenv.projectPathPlaceholder")}
                  className="flex-1"
                />
                <Button
                  variant="outline"
                  onClick={handlePickDirectory}
                  disabled={isEditing}
                >
                  {t("pythonenv.browse")}
                </Button>
              </div>
            </div>
          </div>

          {/* 扫描到的 .env 文件 */}
          <div>
            <Label>{t("pythonenv.scannedEnvFiles")}</Label>
            {scanning ? (
              <div className="text-sm text-muted-foreground py-2">
                {t("pythonenv.scanning")}
              </div>
            ) : envFiles.length > 0 ? (
              <div className="space-y-1 mt-2 max-h-32 overflow-y-auto border rounded p-2">
                {envFiles.map((file) => (
                  <div
                    key={file}
                    className="text-sm font-mono p-1 bg-muted/30 rounded"
                  >
                    {file}
                  </div>
                ))}
              </div>
            ) : path ? (
              <div className="text-sm text-muted-foreground py-2">
                {t("pythonenv.noEnvFiles")}
              </div>
            ) : null}
          </div>

          {/* 字段映射 */}
          <div>
            <Label>{t("pythonenv.fieldMapping")}</Label>
            <p className="text-xs text-muted-foreground mb-2">
              {t("pythonenv.fieldMappingHint")}
            </p>
            <div className="grid grid-cols-3 gap-2">
              <div>
                <Label className="text-xs">URL</Label>
                <Input
                  value={fieldMapping.url || ""}
                  onChange={(e) =>
                    handleFieldMappingChange("url", e.target.value)
                  }
                  placeholder="OPENAI_BASE_URL"
                  className="font-mono text-sm"
                />
              </div>
              <div>
                <Label className="text-xs">API Key</Label>
                <Input
                  value={fieldMapping.apiKey || ""}
                  onChange={(e) =>
                    handleFieldMappingChange("apiKey", e.target.value)
                  }
                  placeholder="OPENAI_API_KEY"
                  className="font-mono text-sm"
                />
              </div>
              <div>
                <Label className="text-xs">{t("pythonenv.modelName")}</Label>
                <Input
                  value={fieldMapping.modelName || ""}
                  onChange={(e) =>
                    handleFieldMappingChange("modelName", e.target.value)
                  }
                  placeholder="MODEL_NAME"
                  className="font-mono text-sm"
                />
              </div>
            </div>
          </div>

          {/* 要写入的值 */}
          <div>
            <Label>{t("pythonenv.valuesToWrite")}</Label>
            <p className="text-xs text-muted-foreground mb-2">
              {t("pythonenv.valuesHint")}
            </p>
            <div className="grid grid-cols-3 gap-2">
              <div>
                <Label className="text-xs">URL</Label>
                <Input
                  value={values.url || ""}
                  onChange={(e) => handleValueChange("url", e.target.value)}
                  placeholder="https://api.example.com"
                />
              </div>
              <div>
                <Label className="text-xs">API Key</Label>
                <Input
                  type="password"
                  value={values.apiKey || ""}
                  onChange={(e) => handleValueChange("apiKey", e.target.value)}
                  placeholder="sk-xxx"
                />
              </div>
              <div>
                <Label className="text-xs">{t("pythonenv.model")}</Label>
                <Input
                  value={values.modelName || ""}
                  onChange={(e) =>
                    handleValueChange("modelName", e.target.value)
                  }
                  placeholder="gpt-4"
                />
              </div>
            </div>
          </div>

          {/* 操作按钮 */}
          <div className="flex justify-end gap-2 pt-4">
            <Button variant="outline" onClick={onClose}>
              {t("common.cancel")}
            </Button>
            <Button onClick={handleSubmit} disabled={loading}>
              {loading
                ? t("pythonenv.saving")
                : isEditing
                  ? t("pythonenv.update")
                  : t("pythonenv.add")}
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
};

export default PythonProjectForm;
