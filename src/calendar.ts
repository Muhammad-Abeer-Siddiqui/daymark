import type { Series } from "./chart";
import { addDays, format, fromDay, today } from "./dates";
import { h, number } from "./ui";

const WEEKDAYS = ["M", "T", "W", "T", "F", "S", "S"];

export interface CalendarOptions {
  series: Series[];
  /** Days outside this range are dimmed. */
  start: string;
  end: string;
  selected: string | null;
  onDay: (day: string) => void;
}

/** First and last day shown in the full-week grid around a month. */
export function monthGrid(day: string): { start: string; end: string } {
  const first = `${day.slice(0, 7)}-01`;
  const last = addDays(monthAfter(first), -1);
  return {
    start: addDays(first, -weekday(first)),
    end: addDays(last, 6 - weekday(last)),
  };
}

/** Days since Monday. */
export function weekday(day: string): number {
  return (fromDay(day).getDay() + 6) % 7;
}

function monthAfter(first: string): string {
  return `${addDays(first, 31).slice(0, 7)}-01`;
}

function isDone(item: Series, values: Map<string, number>, day: string): boolean {
  return (values.get(day) ?? 0) > 0 || (item.visits?.has(day) ?? false);
}

function valuesByDay(series: Series[]): Map<string, number>[] {
  return series.map((item) => new Map(item.points.map((point) => [point.key, point.value])));
}

/**
 * How strongly to colour each day. One series uses its amount; several use how many of
 * them were done.
 */
function shading(series: Series[]): (day: string) => string {
  const values = valuesByDay(series);
  const strength = (day: string): number =>
    series.length === 1
      ? (values[0].get(day) ?? 0)
      : series.filter((item, index) => isDone(item, values[index], day)).length;
  const best =
    series.length === 1 ? Math.max(0, ...values[0].values()) : Math.max(series.length, 1);
  const color = (series.length === 1 && series[0].color) || "#338ced";

  return (day) => {
    const value = strength(day);
    if (!series.some((item, index) => isDone(item, values[index], day))) return "";
    const alpha = Math.round((0.25 + 0.45 * (value / Math.max(best, 1))) * 255);
    return color + alpha.toString(16).padStart(2, "0");
  };
}

export function monthCalendar(month: string, options: CalendarOptions): HTMLElement {
  const { series, start, end, selected, onDay } = options;
  const values = valuesByDay(series);
  const shade = shading(series);
  const grid = monthGrid(month);
  const now = today();
  const cells: HTMLElement[] = [];

  for (let day = grid.start; day <= grid.end; day = addDays(day, 1)) {
    const current = day;
    const done = series.filter((item, index) => isDone(item, values[index], day));
    const amount = values[0].get(day) ?? 0;
    const names = done.map((item) => {
      const value = values[series.indexOf(item)].get(day) ?? 0;
      return `${item.name}: ${value > 0 ? item.format(value) : "yes"}`;
    });
    const cell = h(
      "button",
      {
        type: "button",
        className: day < start || day > end ? "outside" : "",
        disabled: day > now,
        onclick: () => onDay(current),
      },
      String(fromDay(day).getDate()),
      series.length === 1
        ? h("small", {
            textContent:
              amount > 0 ? number(amount) : done.length > 0 ? "✓" : "",
          })
        : h(
            "span",
            { className: "dots" },
            ...done.map((item) => {
              const dot = h("i", {});
              if (item.color) dot.style.background = item.color;
              return dot;
            }),
          ),
    );
    if (series.length === 1) cell.style.background = shade(day);
    cell.setAttribute("aria-pressed", String(day === selected));
    cell.setAttribute(
      "aria-label",
      `${format(fromDay(day), { day: "numeric", month: "long" })}. ${names.join(", ") || "Nothing logged"}`,
    );
    cells.push(cell);
  }

  return h(
    "div",
    { className: "calendar" },
    ...WEEKDAYS.map((name) => h("span", { className: "weekday", textContent: name })),
    ...cells,
  );
}

/** Twelve small months. Tapping one opens it. */
export function yearCalendar(
  year: string,
  series: Series[],
  onMonth: (month: string) => void,
): HTMLElement {
  const shade = shading(series);
  const now = today();
  return h(
    "div",
    { className: "year" },
    ...Array.from({ length: 12 }, (_, index) => {
      const first = `${year}-${String(index + 1).padStart(2, "0")}-01`;
      const after = monthAfter(first);
      const days: HTMLElement[] = [];
      for (let day = first; day < after; day = addDays(day, 1)) {
        const cell = h("i", {});
        cell.style.background = shade(day);
        if (day === first) cell.style.gridColumnStart = String(weekday(first) + 1);
        days.push(cell);
      }
      const element = h(
        "button",
        { type: "button", disabled: first > now, onclick: () => onMonth(first) },
        h("small", { textContent: format(fromDay(first), { month: "short" }) }),
        h("span", { className: "days" }, ...days),
      );
      element.setAttribute("aria-label", `Open ${format(fromDay(first), { month: "long" })}`);
      return element;
    }),
  );
}
