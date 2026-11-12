import { PauseIcon, PlayIcon, SkipForwardIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/shared/ui/button";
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

/** One row: pause or play, the current track, next track and volume. */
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

  return (
    <>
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
      <span className="flex min-w-0 flex-1 flex-col text-left leading-[1.3] text-muted-foreground">
        <span
          className={cn("truncate text-[0.9rem] font-medium", view.playing && "text-foreground")}
          title={view.track ? describeTrack(view.track) : undefined}
        >
          {view.track?.title ?? "Nothing playing"}
        </span>
        <span className="truncate text-xs">{describeStatus(view)}</span>
      </span>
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
        className="mx-1 w-20 shrink-0 max-[30rem]:hidden"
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
    </>
  );
}
