import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import { isAppError, type AppError } from "../types/app-error";

/**
 * The only place that calls Tauri's `invoke()`. Feature `*.api.ts` modules
 * use this wrapper so every rejected command surfaces as an `AppError`.
 */
export async function invokeCommand<T>(
  command: string,
  args?: InvokeArgs,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error: unknown) {
    // AppError is a plain { code, message } object, the shape Rust sends.
    // eslint-disable-next-line @typescript-eslint/only-throw-error
    throw toAppError(error);
  }
}

function toAppError(error: unknown): AppError {
  if (isAppError(error)) {
    return { code: error.code, message: error.message };
  }
  return {
    code: "unknown",
    message: "An unexpected error occurred.",
  };
}
