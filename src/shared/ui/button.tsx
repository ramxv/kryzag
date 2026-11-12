import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

/** Igui's block buttons: thick border, hard shadow that presses in, heavy caps. */
const IGUI_BLOCK =
  "igui:border-2 igui:border-border-strong igui:px-[1.1rem] igui:py-[0.6rem] igui:text-[0.8rem] igui:font-bold igui:uppercase igui:tracking-[0.08em] igui:shadow-hard igui:hover:border-primary igui:active:translate-1 igui:active:shadow-none";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-[border-color,background-color,opacity] duration-(--ease) disabled:cursor-default",
  {
    variants: {
      variant: {
        default: cn(
          "rounded-pill border-0 bg-primary font-medium tracking-[0.01em] text-primary-foreground hover:opacity-[0.88] disabled:opacity-35",
          IGUI_BLOCK,
          "igui:border-primary igui:hover:border-border-strong igui:hover:opacity-100",
        ),
        outline: cn(
          "rounded-pill border border-border bg-transparent hover:border-border-strong",
          IGUI_BLOCK,
        ),
        ghost:
          "rounded-control border-0 text-muted-foreground hover:bg-accent hover:text-foreground",
      },
      size: {
        default: "px-[1.1rem] py-2",
        sm: "px-[0.9rem] py-[0.4rem] text-[0.85rem]",
        lg: "px-6 py-[0.8rem]",
        icon: "size-9 p-0",
        "icon-sm": "size-8 p-0",
        "icon-xs": "size-7 p-0",
      },
    },
    defaultVariants: { variant: "outline", size: "default" },
  },
);

type ButtonProps = ComponentProps<"button"> & VariantProps<typeof buttonVariants>;

function Button({ className, variant, size, type = "button", ...props }: ButtonProps) {
  return (
    <button
      data-slot="button"
      type={type}
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  );
}

export { Button, buttonVariants, type ButtonProps };
