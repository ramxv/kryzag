import { Toggle as TogglePrimitive } from "radix-ui";
import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";
import { buttonVariants } from "./button";

/** A two-state button; it looks like an outline Button and marks "on" with the accent. */
function Toggle({ className, ...props }: ComponentProps<typeof TogglePrimitive.Root>) {
  return (
    <TogglePrimitive.Root
      data-slot="toggle"
      className={cn(
        buttonVariants({ variant: "outline" }),
        "data-[state=on]:border-primary igui:data-[state=on]:border-primary",
        className,
      )}
      {...props}
    />
  );
}

export { Toggle };
