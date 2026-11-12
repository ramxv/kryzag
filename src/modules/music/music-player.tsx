import { MusicNotesIcon, PauseIcon, PlayIcon, SkipForwardIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Slider } from "@/shared/ui/slider";
import { cn } from "@/shared/lib/utils";
import type { MusicView } from "./music.types";
import { describeStatus, describeTrack } from "./music.view";

interface MusicPlayerProps {
  view: MusicView;
  onToggle(): void;
  onNext(): void;
  onVolume(volume: number): void;
}

/** Now playing, with pause or play, next track and volume. */
export function MusicPlayer({ view, onToggle, onNext, onVolume }: MusicPlayerProps) {
  const [volume, setVolume] = useState(view.volume);
  // While the slider is dragged, state events must not move it back.
  const dragging = useRef(false);
  useEffect(() => {
    if (!dragging.current) {
      setVolume(view.volume);
    }
  }, [view.volume]);

  const toggleLabel = view.enabled ? "Pause music" : "Play music";
  const lit = view.playing ? "text-foreground" : undefined;

  return (
    <Card className="flex flex-col gap-3 px-4 py-[0.9rem]">
      <div className="flex items-center gap-3 text-muted-foreground">
        <MusicNotesIcon className={cn("shrink-0", lit)} />
        <span className="flex min-w-0 flex-col leading-[1.3]">
          <span
            className={cn("truncate font-medium", lit)}
            title={view.track ? describeTrack(view.track) : undefined}
          >
            {view.track?.title ?? "Nothing playing"}
          </span>
          <span className="truncate text-[0.8rem]">{describeStatus(view)}</span>
        </span>
      </div>
      <div className="flex items-center gap-1">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-pressed={view.enabled}
          aria-label={toggleLabel}
          title={toggleLabel}
          onClick={onToggle}
        >
          {view.enabled ? <PauseIcon /> : <PlayIcon />}
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label="Next track"
          title="Next track"
          onClick={onNext}
        >
          <SkipForwardIcon />
        </Button>
        <Slider
          aria-label="Music volume"
          className="ml-2 min-w-0 flex-1"
          min={0}
          max={100}
          step={1}
          value={[volume]}
          onValueChange={([next]) => {
            dragging.current = true;
            setVolume(next);
            onVolume(next);
          }}
          onValueCommit={() => {
            dragging.current = false;
          }}
        />
      </div>
    </Card>
  );
}
