import { MinusIcon, PlusIcon } from "@phosphor-icons/react";
import { Button } from "@/shared/ui/button";
import { cardStyles } from "@/shared/ui/card";
import { cn } from "@/shared/lib/utils";
import { describeSpan, parseDuration, type Block } from "./duration";

interface DurationFieldProps {
  block: Block;
  label: string;
  value: string;
  invalid: boolean;
  /** `id` of the hint that describes the field. */
  describedBy: string;
  onChange(raw: string): void;
  onStep(direction: 1 | -1, large: boolean): void;
  onBlur(): void;
}

/** A duration tile: a mm:ss input with minus and plus steppers. */
export function DurationField({
  block,
  label,
  value,
  invalid,
  describedBy,
  onChange,
  onStep,
  onBlur,
}: DurationFieldProps) {
  const id = `duration-${block}`;
  const seconds = parseDuration(value);

  const stepper = (direction: 1 | -1) => (
    <Button
      variant="ghost"
      size="icon-xs"
      tabIndex={-1}
      aria-label={`${direction > 0 ? "Increase" : "Decrease"} ${label.toLowerCase()} by one minute`}
      className="opacity-45 group-focus-within:opacity-100 group-hover:opacity-100"
      // Keep focus where it is so the steppers never steal it from the input.
      onMouseDown={(event) => event.preventDefault()}
      onClick={(event) => onStep(direction, event.shiftKey)}
    >
      {direction > 0 ? <PlusIcon className="size-4" /> : <MinusIcon className="size-4" />}
    </Button>
  );

  return (
    <div
      className={cn(
        cardStyles,
        "group flex flex-col items-center gap-[0.35rem] rounded-tile px-2 pt-4 pb-[1.1rem] transition-colors duration-(--ease)",
        invalid
          ? "border-destructive igui:border-destructive"
          : "focus-within:border-border-strong igui:focus-within:border-primary",
      )}
    >
      <label
        htmlFor={id}
        className="cursor-text text-xs tracking-[0.12em] text-muted-foreground uppercase igui:font-bold igui:tracking-[0.1em]"
      >
        {label}
      </label>
      <div className="flex items-center gap-1">
        {stepper(-1)}
        <input
          id={id}
          name={block}
          type="text"
          inputMode="numeric"
          maxLength={6}
          autoComplete="off"
          spellCheck={false}
          role="spinbutton"
          aria-invalid={invalid}
          aria-describedby={describedBy}
          aria-valuenow={seconds ?? undefined}
          aria-valuetext={seconds === null ? undefined : describeSpan(seconds)}
          title="Type minutes or mm:ss. Use ↑ ↓ to adjust, Shift for 5 minutes."
          className="w-[5ch] min-w-0 border-0 bg-transparent p-0 text-center text-[2.25rem] leading-normal font-light tabular-nums outline-none igui:font-extrabold igui:tracking-[-0.03em]"
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onBlur={onBlur}
          onKeyDown={(event) => {
            if (event.key === "ArrowUp" || event.key === "ArrowDown") {
              event.preventDefault();
              onStep(event.key === "ArrowUp" ? 1 : -1, event.shiftKey);
            }
          }}
        />
        {stepper(1)}
      </div>
    </div>
  );
}
