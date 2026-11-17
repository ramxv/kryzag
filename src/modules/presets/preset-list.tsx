import { PlusIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "@/shared/ui/button";
import type { StartTimerRequest } from "../timer/timer.types";
import { PresetEditor } from "./preset-editor";
import { PresetRow } from "./preset-row";
import type { Preset } from "./presets.types";

interface PresetListProps {
  presets: Preset[];
  selectedId: number | null;
  onPick(preset: Preset): void;
  /** Start a session that is not based on a preset. */
  onNew(): void;
  /** Rejects with an `AppError` when the change is refused. */
  onUpdate(preset: Preset, values: StartTimerRequest): Promise<void>;
  onDelete(preset: Preset): Promise<void>;
}

/** The presets as a list of cards; one of your own can be edited in place. */
export function PresetList({
  presets,
  selectedId,
  onPick,
  onNew,
  onUpdate,
  onDelete,
}: PresetListProps) {
  const [editingId, setEditingId] = useState<number | null>(null);

  return (
    <>
      <Button className="gap-2 rounded-card igui:mr-1.5" onClick={onNew}>
        <PlusIcon className="size-4" />
        New session
      </Button>
      <p className="text-[0.85rem] text-muted-foreground">Or pick a preset to fill in the form.</p>
      <ul className="flex flex-col gap-2 igui:gap-3 igui:pr-1.5 igui:pb-1.5">
        {presets.map((preset) =>
          preset.id === editingId && preset.source === "user" ? (
            <PresetEditor
              key={preset.id}
              preset={preset}
              onCancel={() => setEditingId(null)}
              onSave={async (values) => {
                await onUpdate(preset, values);
                setEditingId(null);
              }}
            />
          ) : (
            <PresetRow
              key={preset.id}
              preset={preset}
              selected={preset.id === selectedId}
              onPick={() => onPick(preset)}
              onEdit={() => setEditingId(preset.id)}
              onDelete={() => onDelete(preset)}
            />
          ),
        )}
      </ul>
      {presets.length === 0 && (
        <p className="text-[0.85rem] text-muted-foreground">
          No presets yet. Tick “Save as a preset” when you start a session.
        </p>
      )}
    </>
  );
}
