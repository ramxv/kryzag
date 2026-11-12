import { clsx, type ClassValue } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

// Teach tailwind-merge the shape tokens from styles.css, so `rounded-tile`
// replaces `rounded-card` instead of sitting beside it.
const twMerge = extendTailwindMerge({
  extend: {
    theme: {
      radius: ["tile", "card", "control", "field", "badge", "pill"],
      shadow: ["hard", "hard-lg", "popover"],
    },
  },
});

/** Joins class names; later Tailwind classes win over earlier conflicting ones. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
