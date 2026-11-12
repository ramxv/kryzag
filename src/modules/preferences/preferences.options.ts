import {
  DesktopIcon,
  MoonIcon,
  SunHorizonIcon,
  SunIcon,
  TreeEvergreenIcon,
  VinylRecordIcon,
  type Icon,
} from "@phosphor-icons/react";
import type { FontChoice, ThemeChoice } from "./preferences.types";

export const THEMES: { value: ThemeChoice; label: string; hint: string; icon: Icon }[] = [
  { value: "system", label: "System", hint: "Match your OS", icon: DesktopIcon },
  { value: "helios", label: "Helios", hint: "Warm light", icon: SunIcon },
  { value: "selene", label: "Selene", hint: "Cool dark", icon: MoonIcon },
  { value: "eos", label: "Eos", hint: "Dark dawn", icon: SunHorizonIcon },
  { value: "igui", label: "Igui", hint: "Brutalist forest", icon: TreeEvergreenIcon },
  { value: "gruvbox", label: "Gruvbox", hint: "Retro on black", icon: VinylRecordIcon },
];

/** `family` is the CSS variable from styles.css, used to preview the font. */
export const FONTS: { value: FontChoice; label: string; hint: string; family: string }[] = [
  { value: "system", label: "System", hint: "Your OS font", family: "var(--font-system)" },
  { value: "inter", label: "Inter", hint: "Clean and neutral", family: "var(--font-inter)" },
  { value: "atkinson", label: "Atkinson", hint: "Easy to read", family: "var(--font-atkinson)" },
  { value: "nunito", label: "Nunito", hint: "Soft and rounded", family: "var(--font-nunito)" },
  { value: "literata", label: "Literata", hint: "Bookish serif", family: "var(--font-literata)" },
  { value: "mono", label: "JetBrains Mono", hint: "Monospace", family: "var(--font-mono)" },
];
