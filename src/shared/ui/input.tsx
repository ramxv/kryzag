import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

function Input({ className, type = "text", ...props }: ComponentProps<"input">) {
  return (
    <input
      data-slot="input"
      type={type}
      className={cn(
        "w-full min-w-0 rounded-field border border-input bg-background px-2 py-[0.35rem] text-[0.95rem] text-foreground tabular-nums outline-none transition-colors duration-(--ease) focus-visible:border-border-strong aria-invalid:border-destructive igui:border-2 igui:border-border-strong igui:focus-visible:border-primary",
        className,
      )}
      {...props}
    />
  );
}

export { Input };
