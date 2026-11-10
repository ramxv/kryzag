import { mountTimer } from "../modules/timer/timer";

export async function startApp(root: HTMLElement): Promise<void> {
  await mountTimer(root);
}
