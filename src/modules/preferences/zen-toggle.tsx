import { Toggle } from "@/shared/ui/toggle";

interface ZenToggleProps {
  enabled: boolean;
  onToggle(): void;
}

export function ZenToggle({ enabled, onToggle }: ZenToggleProps) {
  return (
    <Toggle
      pressed={enabled}
      onPressedChange={onToggle}
      title={enabled ? "Leave Zen mode (Z)" : "Zen mode: show only the clock (Z)"}
    >
      Zen
    </Toggle>
  );
}
