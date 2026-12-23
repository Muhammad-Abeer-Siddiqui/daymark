import { addDays, formatDay, today } from "./dates";

type Child = Node | string | null | false;
type Props<K extends keyof HTMLElementTagNameMap> = Partial<
  Omit<HTMLElementTagNameMap[K], "style" | "children">
> & { attrs?: Record<string, string> };

/** Creates an element. Text is always inserted as text, never as HTML. */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props<K> = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  const { attrs, ...rest } = props;
  Object.assign(element, rest);
  for (const [name, value] of Object.entries(attrs ?? {})) {
    element.setAttribute(name, value);
  }
  element.append(...children.filter((child): child is Node | string => !!child));
  return element;
}

export function showError(error: unknown): void {
  const banner = document.getElementById("error");
  if (!banner) return;
  banner.textContent = error instanceof Error ? error.message : String(error);
  banner.hidden = false;
  window.scrollTo(0, 0);
}

export function clearError(): void {
  const banner = document.getElementById("error");
  if (banner) banner.hidden = true;
}

/** Runs a user action and reports a failure on screen. */
export async function attempt(action: () => Promise<unknown>): Promise<void> {
  clearError();
  try {
    await action();
  } catch (error) {
    showError(error);
  }
}

export function button(
  label: string,
  onTap: () => Promise<unknown> | void,
  className = "",
): HTMLButtonElement {
  return h("button", {
    type: "button",
    className,
    textContent: label,
    onclick: () => void attempt(async () => onTap()),
  });
}

/** A delete button that needs a second tap within three seconds. */
export function deleteButton(
  what: string,
  onDelete: () => Promise<unknown>,
  label = "Delete",
): HTMLButtonElement {
  let armed = false;
  const element = button(
    label,
    async () => {
      if (armed) return onDelete();
      armed = true;
      element.textContent = "Tap to confirm";
      window.setTimeout(() => {
        armed = false;
        element.textContent = label;
      }, 3000);
    },
    "quiet danger",
  );
  element.setAttribute("aria-label", `Delete ${what}`);
  return element;
}

export function form(
  onSubmit: () => Promise<unknown>,
  className: string,
  ...children: Child[]
): HTMLFormElement {
  return h(
    "form",
    {
      className,
      noValidate: true,
      onsubmit: (event: Event) => {
        event.preventDefault();
        void attempt(onSubmit);
      },
    },
    ...children,
  );
}

export function field(label: string, control: HTMLElement): HTMLLabelElement {
  return h("label", { className: "field" }, h("span", { textContent: label }), control);
}

export function numberFrom(input: HTMLInputElement, what: string): number {
  const value = Number(input.value.trim().replace(",", "."));
  if (input.value.trim() === "" || !Number.isFinite(value)) {
    throw new Error(`Enter ${what}.`);
  }
  return value;
}

export function wholeNumberFrom(input: HTMLInputElement, what: string): number {
  const value = numberFrom(input, what);
  if (!Number.isInteger(value)) throw new Error(`Enter ${what} as a whole number.`);
  return value;
}

export function panel(title: string, ...children: Child[]): HTMLElement {
  return h("section", { className: "panel" }, h("h2", { textContent: title }), ...children);
}

export function empty(text: string): HTMLElement {
  return h("p", { className: "empty", textContent: text });
}

export function stepper(
  label: string,
  previous: () => void,
  next: (() => void) | null,
): HTMLElement {
  const back = button("‹", previous, "step");
  back.setAttribute("aria-label", "Earlier");
  const forward = button("›", () => next?.(), "step");
  forward.setAttribute("aria-label", "Later");
  forward.disabled = next === null;
  return h("header", { className: "stepper" }, back, h("h1", { textContent: label }), forward);
}

export function dayStepper(day: string, onChange: (day: string) => void): HTMLElement {
  return stepper(
    formatDay(day),
    () => onChange(addDays(day, -1)),
    day < today() ? () => onChange(addDays(day, 1)) : null,
  );
}

export function number(value: number): string {
  return value.toLocaleString("en-GB", { maximumFractionDigits: 1 });
}

export function plural(count: number, one: string, many = `${one}s`): string {
  return `${number(count)} ${count === 1 ? one : many}`;
}
