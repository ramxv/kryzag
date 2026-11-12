import { useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import { Button } from "@/shared/ui/button";
import { cardStyles } from "@/shared/ui/card";
import { Input } from "@/shared/ui/input";
import { Label } from "@/shared/ui/label";
import { cn } from "@/shared/lib/utils";
import { formatDuration, sanitizeDuration, validate } from "../timer/duration";
import type { StartTimerRequest } from "../timer/timer.types";
import type { Preset } from "./presets.types";

interface PresetEditorProps {
  preset: Preset;
  onCancel(): void;
  /** Rejects with an `AppError` when Rust refuses the values. */
  onSave(values: StartTimerRequest): Promise<void>;
}

/** Edits a preset in place, where its card was. Escape cancels. */
export function PresetEditor({ preset, onCancel, onSave }: PresetEditorProps) {
  const [name, setName] = useState(preset.name);
  const [focus, setFocus] = useState(formatDuration(preset.focusSeconds));
  const [brk, setBrk] = useState(formatDuration(preset.breakSeconds));
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);

  return (
    <li>
      <form
        noValidate
        aria-label={`Edit ${preset.name}`}
        className={cn(cardStyles, "grid grid-cols-2 gap-2 border-primary p-3")}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            onCancel();
          }
        }}
        onSubmit={(event) => {
          event.preventDefault();
          const result = validate(name, focus, brk);
          if (!result.ok) {
            setError(result.message);
            return;
          }
          setSaving(true);
          setError("");
          onSave(result.request).catch((failure: unknown) => {
            setSaving(false);
            setError(errorMessage(failure, "Could not save the preset."));
          });
        }}
      >
        <Label className="col-span-full flex min-w-0 flex-col gap-[0.2rem]">
          <span>Name</span>
          <Input
            name="name"
            maxLength={80}
            autoComplete="off"
            spellCheck={false}
            autoFocus
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </Label>
        <Label className="flex min-w-0 flex-col gap-[0.2rem]">
          <span>Focus</span>
          <Input
            name="focus"
            inputMode="numeric"
            autoComplete="off"
            value={focus}
            onChange={(event) => setFocus(sanitizeDuration(event.target.value))}
          />
        </Label>
        <Label className="flex min-w-0 flex-col gap-[0.2rem]">
          <span>Break</span>
          <Input
            name="break"
            inputMode="numeric"
            autoComplete="off"
            value={brk}
            onChange={(event) => setBrk(sanitizeDuration(event.target.value))}
          />
        </Label>
        {error && (
          <p role="alert" className="col-span-full text-[0.8rem] text-destructive">
            {error}
          </p>
        )}
        <div className="col-span-full flex flex-wrap justify-end gap-2 igui:gap-3">
          <Button size="sm" onClick={onCancel}>
            Cancel
          </Button>
          <Button type="submit" variant="default" size="sm" disabled={saving}>
            Save
          </Button>
        </div>
      </form>
    </li>
  );
}
