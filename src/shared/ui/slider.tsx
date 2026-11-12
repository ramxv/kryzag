import { Slider as SliderPrimitive } from "radix-ui";
import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

interface SliderProps extends ComponentProps<typeof SliderPrimitive.Root> {
  /** Names the thumb for assistive technology. */
  "aria-label": string;
}

/** A single-thumb slider. */
function Slider({ className, "aria-label": label, ...props }: SliderProps) {
  return (
    <SliderPrimitive.Root
      data-slot="slider"
      className={cn("relative flex h-5 touch-none items-center select-none", className)}
      {...props}
    >
      <SliderPrimitive.Track
        data-slot="slider-track"
        className="relative h-1 grow overflow-hidden rounded-pill bg-muted igui:h-1.5"
      >
        <SliderPrimitive.Range
          data-slot="slider-range"
          className="absolute h-full bg-foreground igui:bg-primary"
        />
      </SliderPrimitive.Track>
      <SliderPrimitive.Thumb
        data-slot="slider-thumb"
        aria-label={label}
        className="block size-3.5 rounded-pill border border-foreground bg-card igui:border-2 igui:border-primary"
      />
    </SliderPrimitive.Root>
  );
}

export { Slider };
