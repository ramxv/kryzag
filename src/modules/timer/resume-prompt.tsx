import { Button } from "@/shared/ui/button";
import type { PendingSession } from "./timer.types";
import { describePending } from "./timer.view";

interface ResumePromptProps {
  pending: PendingSession;
  onContinue(): void;
  onStartNew(): void;
}

/** Shown at launch when Kryzag closed mid-session: resume it or start fresh. */
export function ResumePrompt({ pending, onContinue, onStartNew }: ResumePromptProps) {
  return (
    <div className="flex flex-col items-center gap-3">
      <p className="text-xl igui:font-extrabold igui:tracking-[0.02em] igui:uppercase">
        Continue your last session?
      </p>
      <p className="text-muted-foreground">{describePending(pending)}</p>
      <div className="flex flex-wrap justify-center gap-3 igui:gap-x-[1.1rem] igui:gap-y-4">
        <Button variant="default" size="lg" onClick={onContinue}>
          Continue
        </Button>
        <Button onClick={onStartNew}>Start new</Button>
      </div>
    </div>
  );
}
