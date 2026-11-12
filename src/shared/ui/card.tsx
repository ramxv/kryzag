import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

/**
 * The card surface, also usable on a `<button>` or `<form>` through
 * `className={cardStyles}`.
 */
const cardStyles =
  "rounded-card border border-border bg-card igui:border-2 igui:border-border-strong igui:shadow-hard";

function Card({ className, ...props }: ComponentProps<"div">) {
  return <div data-slot="card" className={cn(cardStyles, className)} {...props} />;
}

export { Card, cardStyles };
