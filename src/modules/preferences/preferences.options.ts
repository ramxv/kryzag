import {
  CloudFogIcon,
  DesktopIcon,
  MoonIcon,
  SunHorizonIcon,
  SunIcon,
  TreeEvergreenIcon,
  VinylRecordIcon,
  type Icon,
} from "@phosphor-icons/react";
import type { AccentChoice, FontChoice, ThemeChoice } from "./preferences.types";

export const THEMES: { value: ThemeChoice; label: string; hint: string; icon: Icon }[] = [
  { value: "system", label: "System", hint: "Match your OS", icon: DesktopIcon },
  { value: "eos", label: "Eos", hint: "Dark dawn", icon: SunHorizonIcon },
  { value: "gruvbox", label: "Gruvbox", hint: "Retro on black", icon: VinylRecordIcon },
  { value: "helios", label: "Helios", hint: "Warm light", icon: SunIcon },
  { value: "igui", label: "Igui", hint: "Brutalist forest", icon: TreeEvergreenIcon },
  { value: "kryeohs", label: "Kryeohs", hint: "Calm apocalypse", icon: CloudFogIcon },
  { value: "selene", label: "Selene", hint: "Cool dark", icon: MoonIcon },
];

/** Igui's accents. `color` is the CSS variable from styles.css, for the swatch. */
export const ACCENTS: { value: AccentChoice; label: string; hint: string; color: string }[] = [
  { value: "moss", label: "Moss", hint: "Lime green", color: "var(--accent-moss)" },
  { value: "ember", label: "Ember", hint: "Warm orange", color: "var(--accent-ember)" },
  { value: "glacier", label: "Glacier", hint: "Icy cyan", color: "var(--accent-glacier)" },
  { value: "orchid", label: "Orchid", hint: "Soft magenta", color: "var(--accent-orchid)" },
  { value: "bone", label: "Bone", hint: "Off-white", color: "var(--accent-bone)" },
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
