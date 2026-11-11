/** How long a destructive button waits for its confirming second click. */
const CONFIRM_MS = 4000;

/**
 * Makes a destructive button ask for confirmation: the first click turns it
 * into "<confirmText>", and only a second click within a few seconds runs
 * `action`. Moving focus away or waiting cancels.
 */
export function bindConfirm(
  button: HTMLButtonElement,
  confirmText: string,
  action: () => void,
): void {
  const original = { html: button.innerHTML, label: button.getAttribute("aria-label") };
  let timer: number | undefined;

  const disarm = (): void => {
    window.clearTimeout(timer);
    if (button.dataset.confirming === undefined) {
      return;
    }
    delete button.dataset.confirming;
    button.innerHTML = original.html;
    if (original.label === null) {
      button.removeAttribute("aria-label");
    } else {
      button.setAttribute("aria-label", original.label);
    }
  };

  button.addEventListener("click", () => {
    if (button.dataset.confirming !== undefined) {
      disarm();
      action();
      return;
    }
    button.dataset.confirming = "";
    button.textContent = confirmText;
    button.setAttribute("aria-label", confirmText);
    timer = window.setTimeout(disarm, CONFIRM_MS);
  });
  button.addEventListener("blur", disarm);
}
