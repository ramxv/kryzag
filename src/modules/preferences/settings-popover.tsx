import { GearSixIcon } from "@phosphor-icons/react";
import { useState, type ReactNode } from "react";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/shared/ui/accordion";
import { Button } from "@/shared/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/ui/popover";
import { RadioGroup, RadioGroupItem } from "@/shared/ui/radio-group";
import { FONTS, THEMES } from "./preferences.options";
import type { FontChoice, Preferences, ThemeChoice } from "./preferences.types";

interface SettingsPopoverProps {
  preferences: Preferences;
  onTheme(theme: ThemeChoice): void;
  onFont(font: FontChoice): void;
}

/**
 * A gear button that opens the settings: theme, then font. The sections work
 * as an accordion and their headers show the current choice.
 */
export function SettingsPopover({ preferences, onTheme, onFont }: SettingsPopoverProps) {
  const [section, setSection] = useState("");
  const theme = THEMES.find((option) => option.value === preferences.theme);
  const font = FONTS.find((option) => option.value === preferences.font);

  return (
    // Every section starts closed each time the popover opens.
    <Popover onOpenChange={() => setSection("")}>
      <PopoverTrigger asChild>
        <Button
          variant="ghost"
          size="icon"
          aria-label="Settings"
          title="Settings"
          className="data-[state=open]:bg-accent data-[state=open]:text-foreground"
        >
          <GearSixIcon />
        </Button>
      </PopoverTrigger>
      <PopoverContent aria-label="Settings" className="w-60">
        <Accordion type="single" collapsible value={section} onValueChange={setSection}>
          <Section id="theme" label="Theme" value={theme?.label}>
            <RadioGroup
              aria-label="Theme"
              value={preferences.theme}
              onValueChange={(value) => onTheme(value as ThemeChoice)}
            >
              {THEMES.map(({ value, label, hint, icon: ThemeIcon }) => (
                <RadioGroupItem
                  key={value}
                  value={value}
                  leading={<ThemeIcon />}
                  label={label}
                  hint={hint}
                />
              ))}
            </RadioGroup>
          </Section>
          <Section id="font" label="Font" value={font?.label}>
            <RadioGroup
              aria-label="Font"
              value={preferences.font}
              onValueChange={(value) => onFont(value as FontChoice)}
            >
              {FONTS.map(({ value, label, hint, family }) => (
                // Each font's name is shown in that font, as a preview.
                <RadioGroupItem
                  key={value}
                  value={value}
                  leading={
                    <span aria-hidden className="text-[0.95rem]" style={{ fontFamily: family }}>
                      Aa
                    </span>
                  }
                  label={<span style={{ fontFamily: family }}>{label}</span>}
                  hint={hint}
                />
              ))}
            </RadioGroup>
          </Section>
        </Accordion>
      </PopoverContent>
    </Popover>
  );
}

interface SectionProps {
  id: string;
  label: string;
  /** The current choice, shown in the header. */
  value: string | undefined;
  children: ReactNode;
}

function Section({ id, label, value, children }: SectionProps) {
  return (
    <AccordionItem value={id}>
      <AccordionTrigger>
        <span className="flex-1 text-[0.9rem] igui:font-bold igui:tracking-[0.1em] igui:uppercase">
          {label}
        </span>
        <span className="text-[0.8rem] text-muted-foreground">{value}</span>
      </AccordionTrigger>
      <AccordionContent>{children}</AccordionContent>
    </AccordionItem>
  );
}
