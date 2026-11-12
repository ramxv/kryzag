import type { ReactNode } from "react";
import { HistoryPanel } from "@/modules/history/history-panel";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/ui/tabs";

const PANEL = "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pb-5";

export type LibraryTab = "presets" | "history";

interface LibrarySidebarProps {
  tab: LibraryTab;
  onTabChange(tab: LibraryTab): void;
  /** The presets panel. */
  presets: ReactNode;
  /** Shown beside the tabs, e.g. the settings button. */
  actions: ReactNode;
}

/**
 * The left sidebar's contents: Presets and History tabs. History loads when
 * its tab is shown, so it is always current.
 */
export function LibrarySidebar({ tab, onTabChange, presets, actions }: LibrarySidebarProps) {
  return (
    <Tabs
      value={tab}
      onValueChange={(value) => onTabChange(value as LibraryTab)}
      className="flex min-h-0 flex-1 flex-col gap-4"
    >
      {/* Left padding leaves room for the sidebar toggle in the corner. */}
      <header className="flex items-center justify-between gap-2 pl-11">
        <TabsList aria-label="Sidebar">
          <TabsTrigger value="presets">Presets</TabsTrigger>
          <TabsTrigger value="history">History</TabsTrigger>
        </TabsList>
        {actions}
      </header>
      <TabsContent value="presets" className={PANEL}>
        {presets}
      </TabsContent>
      <TabsContent value="history" className={PANEL}>
        <HistoryPanel />
      </TabsContent>
    </Tabs>
  );
}
