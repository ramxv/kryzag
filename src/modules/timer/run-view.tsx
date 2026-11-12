import type { ReactNode } from "react";
import { Button } from "@/shared/ui/button";
import { cn } from "@/shared/lib/utils";
import { TimerClock } from "./timer-clock";
import { availableActions, phaseLabel, promptText, type TimerAction } from "./timer.view";
import type { TimerReading } from "./use-timer";

interface RunViewProps {
  reading: TimerReading;
  /** Zen mode: fade everything but the clock and the controls. */
  quiet: boolean;
  /** Zen mode: fade the controls too, until there is activity. */
  controlsHidden: boolean;
  onAction(action: TimerAction): void;
  /** Extra controls after the timer's own, such as the Zen toggle. */
  extraControls?: ReactNode;
}

const FADE = "transition-opacity duration-[400ms]";

/** A session in progress: its name, phase, clock and the actions available. */
export function RunView({ reading, quiet, controlsHidden, onAction, extraControls }: RunViewProps) {
  const { snapshot } = reading;
  const faded = cn(FADE, quiet && "opacity-0");
  const prompt = promptText(snapshot);

  return (
    <div className={cn("flex flex-col items-center gap-1", controlsHidden && "cursor-none")}>
      <p className={cn(faded, "igui:font-extrabold igui:tracking-[0.02em] igui:uppercase")}>
        {snapshot.config?.name}
      </p>
      <p
        className={cn(
          faded,
          "text-muted-foreground igui:font-bold igui:tracking-[0.1em] igui:uppercase",
        )}
      >
        {phaseLabel(snapshot)}
      </p>
      <TimerClock reading={reading} />
      {prompt && <p className={cn(faded, "mb-4")}>{prompt}</p>}
      <div
        className={cn(
          FADE,
          "flex flex-wrap justify-center gap-3 igui:gap-x-[1.1rem] igui:gap-y-4",
          controlsHidden && "pointer-events-none opacity-0",
        )}
      >
        {availableActions(snapshot).map(({ action, label }) => (
          <Button
            key={action}
            variant={action === "save" ? "default" : "outline"}
            size={action === "save" ? "lg" : "default"}
            onClick={() => onAction(action)}
          >
            {label}
          </Button>
        ))}
        {extraControls}
      </div>
      <p className={cn(faded, "mt-7 text-muted-foreground")}>
        {snapshot.completedCycles > 0 && `Cycles completed: ${snapshot.completedCycles}`}
      </p>
    </div>
  );
}
