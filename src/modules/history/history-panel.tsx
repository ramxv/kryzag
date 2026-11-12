import { ConfirmButton } from "@/shared/ui/confirm-button";
import { HistoryItem } from "./history-item";
import { useHistory } from "./use-history";

/** Past saved study sessions. It reloads each time it is shown. */
export function HistoryPanel() {
  const { sessions, error, clear } = useHistory();
  if (sessions === null) {
    return null;
  }

  return (
    <section aria-label="Past study sessions" className="flex flex-col gap-2">
      {sessions.length === 0 && !error && (
        <p className="text-[0.85rem] text-muted-foreground">
          No saved sessions yet. Sessions you save appear here.
        </p>
      )}
      <ol className="flex flex-col gap-2 igui:gap-3 igui:pr-1.5">
        {sessions.map((session) => (
          <HistoryItem key={session.id} session={session} />
        ))}
      </ol>
      <p role="alert" className="min-h-5 text-destructive">
        {error}
      </p>
      {sessions.length > 0 && (
        <div className="flex justify-end igui:pr-1.5 igui:pb-1.5">
          <ConfirmButton
            size="sm"
            className="text-muted-foreground"
            confirmText="Clear all sessions?"
            onConfirm={clear}
          >
            Clear history
          </ConfirmButton>
        </div>
      )}
    </section>
  );
}
