import { useEffect, useState } from "react";
import { cn } from "@/shared/lib/utils";
import { Button, type ButtonProps } from "./button";

/** How long a destructive button waits for its confirming second click. */
const CONFIRM_MS = 4000;

interface ConfirmButtonProps extends Omit<ButtonProps, "onClick"> {
  /** Shown instead of the button's content while it waits for the second click. */
  confirmText: string;
  onConfirm(): void;
}

/**
 * A destructive button that asks first: the first click turns it into
 * `confirmText`, and only a second click within a few seconds runs
 * `onConfirm`. Moving focus away or waiting cancels.
 */
function ConfirmButton({
  confirmText,
  onConfirm,
  className,
  children,
  "aria-label": label,
  title,
  ...props
}: ConfirmButtonProps) {
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    if (!confirming) {
      return;
    }
    const timer = window.setTimeout(() => setConfirming(false), CONFIRM_MS);
    return () => window.clearTimeout(timer);
  }, [confirming]);

  return (
    <Button
      {...props}
      aria-label={confirming ? confirmText : label}
      title={confirming ? undefined : title}
      className={cn(
        className,
        confirming &&
          "size-auto h-8 rounded-pill border border-destructive px-[0.6rem] py-0 text-[0.8rem] text-destructive hover:border-destructive hover:bg-transparent hover:text-destructive",
      )}
      onBlur={() => setConfirming(false)}
      onClick={() => {
        setConfirming(!confirming);
        if (confirming) {
          onConfirm();
        }
      }}
    >
      {confirming ? confirmText : children}
    </Button>
  );
}

export { ConfirmButton };
