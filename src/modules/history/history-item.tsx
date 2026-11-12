import { Card } from "@/shared/ui/card";
import { cn } from "@/shared/lib/utils";
import type { SessionSummary } from "./history.types";
import { describeSession, formatDate } from "./history.view";

/** One saved study session. */
export function HistoryItem({ session }: { session: SessionSummary }) {
  return (
    <li>
      <Card className="flex flex-col gap-[0.15rem] px-4 py-3">
        <div className="flex items-baseline justify-between gap-4">
          <span className="font-medium">{session.name}</span>
          <span
            className={cn(
              "text-[0.8rem]",
              session.completed ? "text-foreground" : "text-muted-foreground",
            )}
          >
            {session.completed ? "Completed" : "Incomplete"}
          </span>
        </div>
        <time dateTime={session.startedAt} className="text-[0.85rem] text-muted-foreground">
          {formatDate(session.startedAt)}
        </time>
        <p className="text-[0.85rem] text-muted-foreground">{describeSession(session)}</p>
      </Card>
    </li>
  );
}
