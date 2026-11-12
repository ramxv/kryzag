import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/shared/lib/utils";
import { Button } from "./button";

type Side = "left" | "right";

interface SidebarProps extends ComponentProps<"aside"> {
  side: Side;
  collapsed: boolean;
}

/**
 * A full-height column beside the main view that slides closed. In narrow
 * windows it drops below the main view instead.
 */
function Sidebar({ side, collapsed, className, children, ...props }: SidebarProps) {
  return (
    <aside
      data-slot="sidebar"
      data-collapsed={collapsed || undefined}
      className={cn(
        "sticky top-0 box-border h-screen w-[21rem] flex-none overflow-hidden px-5 pt-5 text-left motion-reduce:transition-none",
        "max-md:static max-md:h-auto max-md:w-auto max-md:border-x-0 max-md:border-t",
        side === "left"
          ? "border-r max-md:order-1 igui:border-r-2 igui:border-border-strong"
          : "border-l max-md:order-2 igui:border-l-2 igui:border-border-strong",
        collapsed
          ? "invisible w-0 border-transparent px-0 [transition:width_220ms_ease,padding_220ms_ease,border-color_220ms_ease,opacity_220ms_ease,visibility_0s_220ms] max-md:hidden"
          : "[transition:width_220ms_ease,padding_220ms_ease,border-color_220ms_ease,opacity_220ms_ease,visibility_0s]",
        className,
      )}
      {...props}
    >
      {/* Fixed width, so the contents don't reflow while the column animates. */}
      <div className="flex h-full w-[18.5rem] flex-col gap-4 max-md:w-auto">{children}</div>
    </aside>
  );
}

interface SidebarToggleProps extends ComponentProps<typeof Button> {
  side: Side;
  collapsed: boolean;
  /** What the toggle shows and hides, e.g. "sidebar". */
  name: string;
  icon: ReactNode;
}

/** One button for both states, fixed in the corner over the sidebar's header. */
function SidebarToggle({ side, collapsed, name, icon, className, ...props }: SidebarToggleProps) {
  const label = collapsed ? `Show ${name}` : `Hide ${name}`;
  return (
    <Button
      variant="ghost"
      size="icon"
      aria-expanded={!collapsed}
      aria-label={label}
      title={label}
      className={cn("fixed top-5 z-20", side === "left" ? "left-5" : "right-5", className)}
      {...props}
    >
      {icon}
    </Button>
  );
}

export { Sidebar, SidebarToggle };
