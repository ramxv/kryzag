import { FolderSimpleIcon } from "@phosphor-icons/react";
import { cn } from "@/shared/lib/utils";
import type { MusicView } from "./music.types";
import { folderHint, folderName } from "./music.view";

interface FolderButtonProps {
  view: MusicView;
  onChoose(): void;
  className?: string;
}

/** Shows the music folder and opens the system folder picker. */
export function FolderButton({ view, onChoose, className }: FolderButtonProps) {
  return (
    <button
      type="button"
      title={view.folder ?? "Choose a music folder"}
      className={cn(
        "flex w-full items-center gap-3 rounded-control px-3 py-2 text-left transition-colors duration-(--ease) hover:bg-background",
        className,
      )}
      onClick={onChoose}
    >
      <FolderSimpleIcon className="shrink-0 text-muted-foreground" />
      <span className="flex min-w-0 flex-1 flex-col leading-tight">
        <span className="truncate text-[0.9rem]">
          {view.folder ? folderName(view.folder) : "Choose a music folder"}
        </span>
        <span className="text-xs text-muted-foreground">{folderHint(view)}</span>
      </span>
    </button>
  );
}
