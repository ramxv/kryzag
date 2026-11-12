import { IconContext, MusicNotesIcon, SidebarSimpleIcon } from "@phosphor-icons/react";
import { useCallback, useState } from "react";
import { MusicPanel } from "@/modules/music/music-panel";
import { useMusic } from "@/modules/music/use-music";
import { SettingsPopover } from "@/modules/preferences/settings-popover";
import { usePreferences } from "@/modules/preferences/use-preferences";
import { useZenMode } from "@/modules/preferences/use-zen-mode";
import { ZenToggle } from "@/modules/preferences/zen-toggle";
import { PresetList } from "@/modules/presets/preset-list";
import type { Preset } from "@/modules/presets/presets.types";
import { matchesPreset, usePresets } from "@/modules/presets/use-presets";
import { discardSession, saveSession } from "@/modules/sessions/session.api";
import { ResumePrompt } from "@/modules/timer/resume-prompt";
import { RunView } from "@/modules/timer/run-view";
import { SetupForm } from "@/modules/timer/setup-form";
import {
  continueSession,
  endSession,
  pauseTimer,
  resetTimer,
  resumeTimer,
  skipBreak,
  startPresetTimer,
  startTimer,
} from "@/modules/timer/timer.api";
import type { StartTimerRequest, TimerSnapshot } from "@/modules/timer/timer.types";
import { isTimed, type TimerAction } from "@/modules/timer/timer.view";
import { useSetupForm } from "@/modules/timer/use-setup-form";
import { useTimer } from "@/modules/timer/use-timer";
import { useStoredFlag } from "@/shared/hooks/use-stored-flag";
import { cn } from "@/shared/lib/utils";
import { Sidebar, SidebarToggle } from "@/shared/ui/sidebar";
import { LibrarySidebar, type LibraryTab } from "./library-sidebar";

const ACTIONS: Record<TimerAction, () => Promise<TimerSnapshot>> = {
  pause: pauseTimer,
  resume: resumeTimer,
  reset: resetTimer,
  skipBreak: skipBreak,
  stop: endSession,
  continue: continueSession,
  end: endSession,
  save: saveSession,
  discard: discardSession,
};

// Phosphor icons, light weight; they inherit `currentColor` from the theme.
const ICONS = { weight: "light", size: "1.25rem" } as const;

/**
 * The composition root. The timer fills the screen; the left sidebar
 * (presets, history, settings) shows while choosing a session, and the right
 * one (music) shows in every state. Feature modules don't know about each
 * other: this component connects them.
 */
export function App() {
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const { preferences, setTheme, setFont, toggleZen } = usePreferences(setError);
  const timer = useTimer(setError);
  const presets = usePresets(setError);
  const music = useMusic(setError);
  const form = useSetupForm();
  // Kept here so the tab survives a session, when the sidebar is not shown.
  const [libraryTab, setLibraryTab] = useState<LibraryTab>("presets");
  const [libraryCollapsed, toggleLibrary] = useStoredFlag("kryos.sidebarCollapsed");
  const [musicCollapsed, toggleMusic] = useStoredFlag("kryos.musicSidebarCollapsed");

  const snapshot = timer.reading?.snapshot ?? null;
  // The launch prompt to resume an interrupted session replaces the setup form.
  const choosing = snapshot?.status === "idle" && timer.pending === null;
  const sessionShown = snapshot !== null && snapshot.status !== "idle";
  // Zen mode only reduces the view while a focus, break or countdown is
  // running or paused; decision prompts always stay visible.
  const timed = snapshot !== null && isTimed(snapshot);
  const zen = preferences.zenMode && timed;
  const revealed = useZenMode({
    enabled: preferences.zenMode,
    sessionShown,
    onToggle: toggleZen,
  });
  const controlsHidden = zen && !revealed;

  /** The existing preset (suggested or saved) that the form currently matches. */
  const request = form.validation.ok ? form.validation.request : null;
  const matching =
    request === null
      ? null
      : (presets.list.find((preset) => matchesPreset(preset, request)) ?? null);

  const { run } = timer;
  const act = useCallback(
    (command: () => Promise<TimerSnapshot>): Promise<boolean> => {
      setError("");
      setNotice("");
      return run(command);
    },
    [run],
  );

  const start = (values: StartTimerRequest, { save }: { save: boolean }): void => {
    void act(async () => {
      if (matching) {
        return startPresetTimer(matching.id);
      }
      if (save) {
        const saved = await presets.save(values);
        return startPresetTimer(saved.id);
      }
      // "Do not save": start from the form values without storing them.
      return startTimer(values);
    });
  };

  const handleAction = (action: TimerAction): void => {
    void act(ACTIONS[action]).then((ok) => {
      if (ok && action === "save") {
        setNotice("Session saved.");
      } else if (ok && action === "discard") {
        setNotice("Session discarded.");
      }
    });
  };

  const updatePreset = async (preset: Preset, values: StartTimerRequest): Promise<void> => {
    const shown = matching?.id === preset.id;
    const updated = await presets.update(preset.id, values);
    // Keep the form in step when it was showing this preset.
    if (shown) {
      form.fill(updated);
    }
  };

  return (
    <IconContext.Provider value={ICONS}>
      <div className="flex min-h-screen max-md:flex-col">
        {choosing && (
          <>
            <SidebarToggle
              side="left"
              name="sidebar"
              icon={<SidebarSimpleIcon />}
              collapsed={libraryCollapsed}
              aria-controls="sidebar"
              onClick={toggleLibrary}
            />
            <Sidebar
              id="sidebar"
              side="left"
              aria-label="Presets and history"
              collapsed={libraryCollapsed}
            >
              <LibrarySidebar
                tab={libraryTab}
                onTabChange={setLibraryTab}
                actions={
                  <SettingsPopover preferences={preferences} onTheme={setTheme} onFont={setFont} />
                }
                presets={
                  <PresetList
                    presets={presets.list}
                    selectedId={matching?.id ?? null}
                    onPick={form.fill}
                    onUpdate={updatePreset}
                    onDelete={(preset) => presets.remove(preset.id)}
                  />
                }
              />
            </Sidebar>
          </>
        )}

        <main className="flex min-w-0 flex-1 flex-col items-center justify-center gap-4 px-6 py-8 text-center">
          {timer.pending && (
            <ResumePrompt
              pending={timer.pending}
              onContinue={() => {
                setError("");
                timer.resumePending();
              }}
              onStartNew={() => {
                setError("");
                timer.discardPending();
              }}
            />
          )}
          {choosing && <SetupForm form={form} saveAllowed={request !== null && !matching} onStart={start} />}
          {sessionShown && timer.reading && (
            <RunView
              reading={timer.reading}
              quiet={zen}
              controlsHidden={controlsHidden}
              onAction={handleAction}
              extraControls={
                timed ? <ZenToggle enabled={preferences.zenMode} onToggle={toggleZen} /> : null
              }
            />
          )}
          <p role="alert" className="min-h-6 text-destructive">
            {error}
          </p>
          <p aria-live="polite" className="min-h-5 text-[0.9rem] text-muted-foreground">
            {notice}
          </p>
        </main>

        {/* In Zen mode the music sidebar fades with the other controls and
            comes back on activity, without moving the clock. */}
        <SidebarToggle
          side="right"
          name="music"
          icon={<MusicNotesIcon />}
          collapsed={musicCollapsed}
          aria-controls="music-sidebar"
          className={cn(
            "transition-opacity duration-200",
            controlsHidden && "pointer-events-none opacity-0",
          )}
          onClick={toggleMusic}
        />
        <Sidebar
          id="music-sidebar"
          side="right"
          aria-label="Music"
          collapsed={musicCollapsed}
          className={cn(controlsHidden && "pointer-events-none opacity-0")}
        >
          <MusicPanel music={music} />
        </Sidebar>
      </div>
    </IconContext.Provider>
  );
}
