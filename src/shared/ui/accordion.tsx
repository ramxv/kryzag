import { CaretDownIcon } from "@phosphor-icons/react";
import { Accordion as AccordionPrimitive } from "radix-ui";
import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

const Accordion = AccordionPrimitive.Root;

function AccordionItem({ className, ...props }: ComponentProps<typeof AccordionPrimitive.Item>) {
  return (
    <AccordionPrimitive.Item
      data-slot="accordion-item"
      className={cn(
        "not-first:mt-0.5 not-first:border-t not-first:border-border not-first:pt-0.5 igui:not-first:border-t-2 igui:not-first:border-border-strong",
        className,
      )}
      {...props}
    />
  );
}

/** The row that opens a section; children sit before the caret. */
function AccordionTrigger({
  className,
  children,
  ...props
}: ComponentProps<typeof AccordionPrimitive.Trigger>) {
  return (
    <AccordionPrimitive.Header className="flex">
      <AccordionPrimitive.Trigger
        data-slot="accordion-trigger"
        className={cn(
          "group flex w-full items-center gap-2 rounded-control p-[0.6rem] text-left transition-colors duration-(--ease) hover:bg-background",
          className,
        )}
        {...props}
      >
        {children}
        <CaretDownIcon className="size-[0.9rem] shrink-0 text-muted-foreground transition-transform duration-(--ease) group-data-[state=open]:rotate-180" />
      </AccordionPrimitive.Trigger>
    </AccordionPrimitive.Header>
  );
}

function AccordionContent({
  className,
  ...props
}: ComponentProps<typeof AccordionPrimitive.Content>) {
  return (
    <AccordionPrimitive.Content
      data-slot="accordion-content"
      className={cn("pb-1", className)}
      {...props}
    />
  );
}

export { Accordion, AccordionContent, AccordionItem, AccordionTrigger };
