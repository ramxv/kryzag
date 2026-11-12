import { PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { errorMessage } from "@/shared/types/app-error";
import { Button } from "@/shared/ui/button";
import { cardStyles } from "@/shared/ui/card";
import { ConfirmButton } from "@/shared/ui/confirm-button";
import { cn } from "@/shared/lib/utils";
import type { Preset } from "./presets.types";

interface PresetRowProps {
  preset: Preset;
  selected: boolean;
  onPick(): void;
  onEdit(): void;
  /** Rejects with an `AppError` when the preset can't be deleted. */
  onDelete(): Promise<void>;
}

/**
 * One preset card. Picking it fills the setup form. Your own presets can be
 * edited and deleted; suggested presets can only be deleted.
 */
export function PresetRow({ preset, selected, onPick, onEdit, onDelete }: PresetRowProps) {
  const [error, setError] = useState("");

  return (
    <li className="group grid grid-cols-[minmax(0,1fr)] gap-1">
      <button
        type="button"
        aria-pressed={selected}
        className={cn(
          cardStyles,
          // Name on top, details below; room on the right for the actions.
          "col-start-1 row-start-1 grid w-full grid-cols-[auto_minmax(0,1fr)] items-baseline gap-x-2 gap-y-[0.15rem] py-3 pr-20 pl-4 text-left transition-colors duration-(--ease) igui:active:translate-1 igui:active:shadow-none",
          selected
            ? "border-primary shadow-[inset_0_0_0_1px_var(--primary)] igui:border-primary igui:shadow-[4px_4px_0_var(--primary)]"
            : "hover:border-border-strong igui:hover:border-primary",
        )}
        onClick={onPick}
      >
        <span className="col-span-full truncate font-medium">{preset.name}</span>
        <span className="text-[0.85rem] text-muted-foreground tabular-nums">
          {minutes(preset.focusSeconds)} / {minutes(preset.breakSeconds)}
        </span>
        {preset.source === "suggested" && (
          <span className="text-xs tracking-[0.04em] text-muted-foreground before:mr-[0.4rem] before:content-['·']">
            Suggested
          </span>
        )}
      </button>
      {/* The actions sit inside the card so every row is the same width. */}
      <div className="col-start-1 row-start-1 mr-2 flex items-center gap-[0.1rem] self-center justify-self-end opacity-0 transition-opacity duration-(--ease) group-focus-within:opacity-100 group-hover:opacity-100">
        {preset.source === "user" && (
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={`Edit ${preset.name}`}
            title={`Edit ${preset.name}`}
            onClick={onEdit}
          >
            <PencilSimpleIcon />
          </Button>
        )}
        <ConfirmButton
          variant="ghost"
          size="icon-sm"
          aria-label={`Delete ${preset.name}`}
          title={`Delete ${preset.name}`}
          confirmText="Delete?"
          onConfirm={() => {
            setError("");
            onDelete().catch((failure: unknown) => {
              setError(errorMessage(failure, "Could not delete the preset."));
            });
          }}
        >
          <TrashIcon />
        </ConfirmButton>
      </div>
      {error && (
        <p role="alert" className="text-[0.8rem] text-destructive">
          {error}
        </p>
      )}
    </li>
  );
}

function minutes(seconds: number): string {
  const whole = Math.floor(seconds / 60);
  const rest = seconds % 60;
  return rest === 0 ? `${whole}m` : `${whole}m ${rest}s`;
}
