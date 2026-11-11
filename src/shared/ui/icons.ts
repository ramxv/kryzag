// Phosphor icons (https://phosphoricons.com), light weight, inlined as SVG so
// they inherit `currentColor` and follow the active theme.
import check from "@phosphor-icons/core/assets/light/check-light.svg?raw";
import desktop from "@phosphor-icons/core/assets/light/desktop-light.svg?raw";
import gearSix from "@phosphor-icons/core/assets/light/gear-six-light.svg?raw";
import minus from "@phosphor-icons/core/assets/light/minus-light.svg?raw";
import moon from "@phosphor-icons/core/assets/light/moon-light.svg?raw";
import pencilSimple from "@phosphor-icons/core/assets/light/pencil-simple-light.svg?raw";
import plus from "@phosphor-icons/core/assets/light/plus-light.svg?raw";
import sidebarSimple from "@phosphor-icons/core/assets/light/sidebar-simple-light.svg?raw";
import sun from "@phosphor-icons/core/assets/light/sun-light.svg?raw";
import sunHorizon from "@phosphor-icons/core/assets/light/sun-horizon-light.svg?raw";
import trash from "@phosphor-icons/core/assets/light/trash-light.svg?raw";

const ICONS = {
  check,
  desktop,
  gearSix,
  minus,
  moon,
  pencilSimple,
  plus,
  sidebarSimple,
  sun,
  sunHorizon,
  trash,
} as const;

export type IconName = keyof typeof ICONS;

/** Decorative icon markup; label the surrounding control instead. */
export function icon(name: IconName, className = ""): string {
  const classes = className ? `icon ${className}` : "icon";
  return `<span class="${classes}" aria-hidden="true">${ICONS[name]}</span>`;
}
