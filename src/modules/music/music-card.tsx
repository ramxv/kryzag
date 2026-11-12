import { PlaylistIcon } from "@phosphor-icons/react";
import { Button } from "@/shared/ui/button";
import { cardStyles } from "@/shared/ui/card";
import { Popover, PopoverAnchor, PopoverContent, PopoverTrigger } from "@/shared/ui/popover";
import { cn } from "@/shared/lib/utils";
import { FolderButton } from "./folder-button";
import { MusicPlayer } from "./music-player";
import { TrackList } from "./track-list";
import type { Music } from "./use-music";

interface MusicCardProps {
  music: Music;
  /** Fade the card out (Zen mode) without moving anything. */
  hidden: boolean;
}

/**
 * The music player: a card floating at the top centre, shown in every timer
 * state. Its last button opens the folder and its tracks in a popover under
 * the card. Until a folder with music is chosen, the card only offers to
 * choose one.
 */
export function MusicCard({ music, hidden }: MusicCardProps) {
  const { view } = music;
  if (!view) {
    return null;
  }

  return (
    <Popover>
      <PopoverAnchor asChild>
        <section
          aria-label="Music"
          className={cn(
            cardStyles,
            "absolute top-4 left-1/2 z-10 flex w-[min(26rem,calc(100%-7rem))] -translate-x-1/2 items-center gap-1 p-1.5 shadow-popover transition-opacity duration-200",
            hidden && "pointer-events-none opacity-0",
          )}
        >
          {view.trackCount === 0 ? (
            <FolderButton view={view} onChoose={music.chooseFolder} />
          ) : (
            <>
              <MusicPlayer
                view={view}
                onToggle={music.toggle}
                onNext={music.next}
                onVolume={music.setVolume}
              />
              <PopoverTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label="Tracks and folder"
                  title="Tracks and folder"
                  className="data-[state=open]:bg-accent data-[state=open]:text-foreground"
                >
                  <PlaylistIcon />
                </Button>
              </PopoverTrigger>
            </>
          )}
        </section>
      </PopoverAnchor>
      <PopoverContent
        align="center"
        aria-label="Tracks and folder"
        className="flex w-(--radix-popover-trigger-width) flex-col gap-1"
      >
        <FolderButton view={view} onChoose={music.chooseFolder} />
        <div className="border-t igui:border-t-2 igui:border-border-strong" />
        <TrackList
          tracks={view.tracks}
          current={view.current}
          playing={view.playing}
          onSelect={music.select}
        />
      </PopoverContent>
    </Popover>
  );
}
