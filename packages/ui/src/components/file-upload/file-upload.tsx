import { cn } from "../../lib/utils";
import { UploadCloud, File, X } from "lucide-react";
import { useState, useCallback, useRef, type DragEvent, type ChangeEvent } from "react";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export interface FileUploadProps {
  /** Callback when files are selected / dropped */
  onUpload: (files: File[]) => void;
  /** Accepted file types (MIME), e.g. "image/*,.pdf" */
  accept?: string;
  /** Maximum file size in bytes */
  maxSize?: number;
  /** Disable the upload area */
  disabled?: boolean;
  /** Additional class name */
  className?: string;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
}

// ---------------------------------------------------------------------------
// FileUpload
// ---------------------------------------------------------------------------

export function FileUpload({
  onUpload,
  accept,
  maxSize,
  disabled = false,
  className,
}: FileUploadProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [isDragOver, setIsDragOver] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selectedFiles, setSelectedFiles] = useState<File[]>([]);

  const validateFiles = useCallback(
    (files: File[]): File[] => {
      const valid: File[] = [];
      for (const file of files) {
        if (maxSize && file.size > maxSize) {
          setError(`File "${file.name}" exceeds ${formatBytes(maxSize)}`);
          continue;
        }
        valid.push(file);
      }
      return valid;
    },
    [maxSize],
  );

  const handleFiles = useCallback(
    (files: File[]) => {
      setError(null);
      const valid = validateFiles(files);
      if (valid.length > 0) {
        setSelectedFiles(valid);
        onUpload(valid);
      }
    },
    [validateFiles, onUpload],
  );

  const handleDragOver = useCallback(
    (e: DragEvent) => {
      e.preventDefault();
      if (!disabled) setIsDragOver(true);
    },
    [disabled],
  );

  const handleDragLeave = useCallback((e: DragEvent) => {
    e.preventDefault();
    setIsDragOver(false);
  }, []);

  const handleDrop = useCallback(
    (e: DragEvent) => {
      e.preventDefault();
      setIsDragOver(false);
      if (disabled) return;
      const files = Array.from(e.dataTransfer.files);
      handleFiles(files);
    },
    [disabled, handleFiles],
  );

  const handleInputChange = useCallback(
    (e: ChangeEvent<HTMLInputElement>) => {
      if (e.target.files) {
        handleFiles(Array.from(e.target.files));
      }
      // Reset input so the same file can be re-selected
      if (inputRef.current) inputRef.current.value = "";
    },
    [handleFiles],
  );

  const removeFile = useCallback(
    (index: number) => {
      setSelectedFiles((prev) => prev.filter((_, i) => i !== index));
    },
    [],
  );

  return (
    <div className={cn("space-y-3", className)}>
      {/* Drop zone */}
      <div
        role="button"
        tabIndex={0}
        className={cn(
          "relative flex flex-col items-center justify-center gap-2 rounded-lg border-2 border-dashed p-8",
          "transition-colors cursor-pointer",
          "hover:border-primary/50 hover:bg-accent/50",
          isDragOver && "border-primary bg-accent/50",
          disabled && "cursor-not-allowed opacity-50",
        )}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        onClick={() => !disabled && inputRef.current?.click()}
        onKeyDown={(e) => {
          if (!disabled && (e.key === "Enter" || e.key === " ")) {
            inputRef.current?.click();
          }
        }}
      >
        <UploadCloud className={cn("h-10 w-10 text-muted-foreground", isDragOver && "text-primary")} />
        <div className="text-center">
          <p className="text-sm font-medium">
            Drag & drop files here, or{" "}
            <span className="text-primary underline">browse</span>
          </p>
          {(accept || maxSize) && (
            <p className="mt-1 text-xs text-muted-foreground">
              {accept && `Accepted: ${accept}`}
              {accept && maxSize && " · "}
              {maxSize && `Max size: ${formatBytes(maxSize)}`}
            </p>
          )}
        </div>
        <input
          ref={inputRef}
          type="file"
          className="hidden"
          accept={accept}
          disabled={disabled}
          multiple
          onChange={handleInputChange}
        />
      </div>

      {/* Error */}
      {error && (
        <p className="text-sm text-destructive">{error}</p>
      )}

      {/* Selected files */}
      {selectedFiles.length > 0 && (
        <ul className="space-y-1">
          {selectedFiles.map((file, index) => (
            <li
              key={`${file.name}-${index}`}
              className="flex items-center gap-2 rounded-md border bg-card px-3 py-2 text-sm"
            >
              <File className="h-4 w-4 text-muted-foreground" />
              <span className="flex-1 truncate">{file.name}</span>
              <span className="text-xs text-muted-foreground">{formatBytes(file.size)}</span>
              <button
                type="button"
                className="rounded-sm p-0.5 text-muted-foreground hover:text-foreground"
                onClick={() => removeFile(index)}
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
