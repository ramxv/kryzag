import type { Ref } from "react";
import { Button } from "@/shared/ui/button";
import { Checkbox } from "@/shared/ui/checkbox";
import { cn } from "@/shared/lib/utils";
import { DurationField } from "./duration-field";
import { describeSpan, type Block, type Field } from "./duration";
import type { StartTimerRequest } from "./timer.types";
import type { SetupForm as SetupFormState } from "./use-setup-form";

const BLOCKS: { block: Block; label: string }[] = [
  { block: "focus", label: "Focus" },
  { block: "break", label: "Break" },
];

interface SetupFormProps {
  form: SetupFormState;
  /** Offer "Save as a preset"; an existing preset cannot be saved again. */
  saveAllowed: boolean;
  onStart(request: StartTimerRequest, options: { save: boolean }): void;
  /** The session name input, so the app can move focus to it. */
  nameRef?: Ref<HTMLInputElement>;
}

/** The form that starts a session: a name and the focus and break durations. */
export function SetupForm({ form, saveAllowed, onStart, nameRef }: SetupFormProps) {
  const { values, validation } = form;
  const invalid = (field: Field): boolean =>
    !validation.ok && validation.fields.includes(field);
  // A name not typed yet is a prompt, not a mistake: no red until there is one.
  const awaitingName = invalid("name") && values.name.trim() === "";

  return (
    <form
      noValidate
      className="flex w-[min(26rem,calc(100vw-3rem))] flex-col gap-7"
      onSubmit={(event) => {
        event.preventDefault();
        if (validation.ok) {
          onStart(validation.request, { save: saveAllowed && form.save });
        }
      }}
    >
      <input
        ref={nameRef}
        name="name"
        type="text"
        maxLength={80}
        placeholder="What are you studying?"
        autoComplete="off"
        spellCheck={false}
        aria-label="Session name"
        aria-invalid={invalid("name") && !awaitingName}
        className="w-full border-0 border-b border-transparent bg-transparent py-1 text-center text-[1.75rem] font-medium outline-none transition-colors duration-(--ease) placeholder:font-normal placeholder:text-muted-foreground hover:border-border focus:border-border-strong aria-invalid:border-destructive igui:font-extrabold igui:tracking-[0.02em] igui:uppercase"
        value={values.name}
        onChange={(event) => form.setName(event.target.value)}
      />
      <div className="grid grid-cols-2 gap-4 max-[26rem]:grid-cols-1">
        {BLOCKS.map(({ block, label }) => (
          <DurationField
            key={block}
            block={block}
            label={label}
            value={values[block]}
            invalid={invalid(block)}
            describedBy="setup-hint"
            onChange={(raw) => form.setDuration(block, raw)}
            onStep={(direction, large) => form.step(block, direction, large)}
            onBlur={() => form.normalize(block)}
          />
        ))}
      </div>
      <p
        id="setup-hint"
        aria-live="polite"
        className={cn(
          "-mt-3 min-h-6 text-center text-sm",
          validation.ok || awaitingName ? "text-muted-foreground" : "text-destructive",
        )}
      >
        {validation.ok
          ? `${describeSpan(validation.request.focusSeconds + validation.request.breakSeconds)} per cycle`
          : validation.message}
      </p>
      {saveAllowed && (
        <label className="flex cursor-pointer items-center gap-2 text-[0.9rem] text-muted-foreground">
          <Checkbox
            name="save"
            checked={form.save}
            onCheckedChange={(checked) => form.setSave(checked === true)}
          />
          <span>Save as a preset</span>
        </label>
      )}
      <Button type="submit" variant="default" size="lg" disabled={!validation.ok}>
        Start session
      </Button>
    </form>
  );
}
