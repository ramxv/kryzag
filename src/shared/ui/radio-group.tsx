import { CheckIcon } from "@phosphor-icons/react";
import { RadioGroup as RadioGroupPrimitive } from "radix-ui";
import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

function RadioGroup({ className, ...props }: ComponentProps<typeof RadioGroupPrimitive.Root>) {
  return (
    <RadioGroupPrimitive.Root
      data-slot="radio-group"
      className={cn("flex flex-col gap-0.5", className)}
      {...props}
    />
  );
}

interface RadioGroupItemProps
  extends Omit<ComponentProps<typeof RadioGroupPrimitive.Item>, "children"> {
  /** Shown before the text: an icon or a sample. */
  leading?: ReactNode;
  label: ReactNode;
  hint?: ReactNode;
}

/**
 * A whole-row radio option: leading mark, label with a hint, and a check when
 * selected. Igui fills the selected row with the accent.
 */
function RadioGroupItem({ className, leading, label, hint, ...props }: RadioGroupItemProps) {
  return (
    <RadioGroupPrimitive.Item
      data-slot="radio-group-item"
      className={cn(
        "group flex items-center gap-3 rounded-control px-[0.6rem] py-2 text-left transition-colors duration-(--ease) hover:bg-background data-[state=checked]:bg-background",
        "igui:data-[state=checked]:bg-primary igui:data-[state=checked]:text-primary-foreground",
        className,
      )}
      {...props}
    >
      {leading && (
        <span className="grid w-5 shrink-0 place-items-center text-muted-foreground group-data-[state=checked]:text-foreground igui:group-data-[state=checked]:text-inherit">
          {leading}
        </span>
      )}
      <span className="flex flex-1 flex-col leading-tight">
        <span className="text-[0.9rem]">{label}</span>
        {hint && (
          <span className="text-xs text-muted-foreground igui:group-data-[state=checked]:text-inherit">
            {hint}
          </span>
        )}
      </span>
      <RadioGroupPrimitive.Indicator data-slot="radio-group-indicator">
        <CheckIcon className="size-4" />
      </RadioGroupPrimitive.Indicator>
    </RadioGroupPrimitive.Item>
  );
}

export { RadioGroup, RadioGroupItem };
