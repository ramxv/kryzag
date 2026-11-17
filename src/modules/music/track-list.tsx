import { cn } from "@/shared/lib/utils";
import type { TrackInfo } from "./music.types";
import { describeTrack, formatLength } from "./music.view";

interface TrackListProps {
  tracks: TrackInfo[];
  /** Index of the current track. */
  current: number | null;
  playing: boolean;
  onSelect(index: number): void;
}

/**
 * Every track in the folder; picking one plays it. Rows have a fixed height
 * so the list shows four at a time and scrolls past that.
 */
export function TrackList({ tracks, current, playing, onSelect }: TrackListProps) {
  return (
    <ol aria-label="Tracks" className="max-h-52 overflow-y-auto overscroll-contain">
      {tracks.map((track, index) => {
        const isCurrent = index === current;
        const length = formatLength(track.durationSeconds);
        return (
          <li key={index}>
            <button
              type="button"
              aria-current={isCurrent || undefined}
              title={describeTrack(track, { artist: false })}
              className={cn(
                "flex h-13 w-full items-center gap-3 rounded-control px-3 text-left focus-visible:-outline-offset-2 text-sm transition-colors duration-(--ease)",
                isCurrent
                  ? "bg-card font-medium text-foreground shadow-[inset_0_0_0_1px_var(--border)] igui:bg-primary igui:text-primary-foreground igui:shadow-none"
                  : "text-muted-foreground hover:bg-card hover:text-foreground",
              )}
              onClick={() => onSelect(index)}
            >
              <span
                className={cn(
                  "min-w-6 shrink-0 text-right text-xs tabular-nums",
                  isCurrent && playing && "text-primary igui:text-inherit",
                )}
              >
                {index + 1}
              </span>
              <span className="flex min-w-0 flex-1 flex-col leading-[1.3]">
                <span className="truncate">{track.title}</span>
                {track.album && (
                  <span
                    className={cn(
                      "truncate text-xs font-normal text-muted-foreground",
                      isCurrent && "igui:text-inherit",
                    )}
                  >
                    {track.album}
                  </span>
                )}
              </span>
              <span className="flex shrink-0 flex-col items-end gap-[0.2rem] leading-[1.3]">
                {length && <span className="text-xs tabular-nums">{length}</span>}
                <span
                  className={cn(
                    "rounded-badge border px-[0.35rem] text-[0.625rem] font-normal tracking-[0.04em] text-muted-foreground",
                    isCurrent && "igui:border-current igui:text-inherit",
                  )}
                >
                  {track.extension.toUpperCase()}
                </span>
              </span>
            </button>
          </li>
        );
      })}
    </ol>
  );
}
