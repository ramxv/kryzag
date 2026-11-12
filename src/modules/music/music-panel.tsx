import { FolderSimpleIcon } from "@phosphor-icons/react";
import { cn } from "@/shared/lib/utils";
import { MusicPlayer } from "./music-player";
import { folderHint, folderName } from "./music.view";
import { TrackList } from "./track-list";
import type { Music } from "./use-music";

/**
 * The music sidebar's contents, shown in every timer state: the player, the
 * folder chooser and the folder's tracks.
 */
export function MusicPanel({ music }: { music: Music }) {
  const { view } = music;

  return (
    <>
      <header className="flex min-h-[2.4rem] items-center pr-11">
        <h2 className="text-[0.95rem] font-medium igui:font-extrabold igui:tracking-[0.02em] igui:uppercase">
          Music
        </h2>
      </header>
      {view && (
        <div className="flex min-h-0 flex-1 flex-col gap-5 igui:pr-1.5">
          {view.trackCount > 0 && (
            <MusicPlayer
              view={view}
              onToggle={music.toggle}
              onNext={music.next}
              onVolume={music.setVolume}
            />
          )}
          <div>
            <p className="mb-[0.35rem] text-[0.85rem] text-muted-foreground igui:font-bold igui:tracking-[0.1em] igui:uppercase">
              Folder
            </p>
            <button
              type="button"
              title={view.folder ?? "Choose a music folder"}
              className={cn(
                "flex w-full items-center gap-3 rounded-card border px-3 py-[0.6rem] text-left transition-colors duration-(--ease) hover:bg-card",
                "igui:border-2 igui:border-border-strong igui:bg-card igui:shadow-hard igui:hover:border-primary igui:active:translate-1 igui:active:shadow-none",
              )}
              onClick={music.chooseFolder}
            >
              <FolderSimpleIcon className="shrink-0 text-muted-foreground" />
              <span className="flex min-w-0 flex-1 flex-col leading-tight">
                <span className="truncate text-[0.9rem]">
                  {view.folder ? folderName(view.folder) : "Choose a folder"}
                </span>
                <span className="text-xs text-muted-foreground">{folderHint(view)}</span>
              </span>
            </button>
          </div>
          {view.tracks.length > 0 && (
            <TrackList
              tracks={view.tracks}
              current={view.current}
              playing={view.playing}
              onSelect={music.select}
            />
          )}
        </div>
      )}
    </>
  );
}
