/** Mirrors the Rust `AppError` serialization: `{ code, message }`. */
export interface AppError {
  code: string;
  message: string;
}

export function isAppError(value: unknown): value is AppError {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === "string" && typeof candidate.message === "string"
  );
}

/** The message to show for a failed command, or `fallback` for anything else. */
export function errorMessage(error: unknown, fallback: string): string {
  return isAppError(error) ? error.message : fallback;
}
