import { api, type Point, type Stats } from "../api";
import { type Bar, barChart } from "../chart";
import { addDays, format, formatDay, fromDay, toDay, today } from "../dates";
import { button, empty, h, number, panel, plural, stepper } from "../ui";

type Period = "day" | "week" | "month" | "year";

const PERIODS: Period[] = ["day", "week", "month", "year"];
let period: Period = "week";
let anchor = today();

interface Range {
  start: string;
  end: string;
  label: string;
  previous: string;
  next: string;
}

function rangeFor(kind: Period, day: string): Range {
  const date = fromDay(day);
  const year = date.getFullYear();
  const month = date.getMonth();
  const range = (start: string, end: string, label: string): Range => ({
    start,
    end,
    label,
    previous: addDays(start, -1),
    next: addDays(end, 1),
  });

  switch (kind) {
    case "day":
      return range(day, day, formatDay(day));
    case "week": {
      const start = addDays(day, -((date.getDay() + 6) % 7));
      const end = addDays(start, 6);
      const short = { day: "numeric", month: "short" } as const;
      return range(
        start,
        end,
        `${format(fromDay(start), short)} – ${format(fromDay(end), short)}`,
      );
    }
    case "month":
      return range(
        toDay(new Date(year, month, 1, 12)),
        toDay(new Date(year, month + 1, 0, 12)),
        format(date, { month: "long", year: "numeric" }),
      );
    case "year":
      return range(`${year}-01-01`, `${year}-12-31`, String(year));
  }
}

function barsFor(kind: Period, range: Range, points: Point[]): Bar[] {
  const values = new Map(points.map((point) => [point.key, point.value]));
  if (kind === "year") {
    return Array.from({ length: 12 }, (_, month) => {
      const key = `${range.start.slice(0, 4)}-${String(month + 1).padStart(2, "0")}`;
      const date = fromDay(`${key}-01`);
      return {
        tick: format(date, { month: "narrow" }),
        name: format(date, { month: "long" }),
        value: values.get(key) ?? 0,
      };
    });
  }
  const bars: Bar[] = [];
  for (let day = range.start; day <= range.end; day = addDays(day, 1)) {
    const date = fromDay(day);
    const number = date.getDate();
    const monthTick = number === 1 || number % 5 === 0 ? String(number) : "";
    bars.push({
      tick: kind === "week" ? format(date, { weekday: "short" }) : monthTick,
      name: format(date, { weekday: "short", day: "numeric", month: "short" }),
      value: values.get(day) ?? 0,
    });
  }
  return bars;
}

const total = (points: Point[]): number =>
  points.reduce((sum, point) => sum + point.value, 0);

export async function statsScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const range = rangeFor(period, anchor);
  const data = await api.stats(range.start, range.end, period === "year" ? "month" : "day");
  const move = (day: string): void => {
    anchor = day > today() ? today() : day;
    void refresh();
  };

  return [
    h(
      "div",
      { className: "segments" },
      ...PERIODS.map((item) => {
        const element = button(item[0].toUpperCase() + item.slice(1), () => {
          period = item;
          anchor = today();
          return refresh();
        });
        element.setAttribute("aria-pressed", String(item === period));
        return element;
      }),
    ),
    stepper(
      range.label,
      () => move(range.previous),
      range.next <= today() ? () => move(range.next) : null,
    ),
    ...sections(data, range),
    await about(),
  ];
}

function line(label: string, value: string): HTMLElement {
  return h(
    "div",
    { className: "row" },
    h("span", { textContent: label }),
    h("span", { className: "value", textContent: value }),
  );
}

function sections(data: Stats, range: Range): HTMLElement[] {
  const chart = (
    title: string,
    points: Point[],
    formatValue: (value: number) => string,
    goal?: number,
  ): HTMLElement | false =>
    period !== "day" && barChart(title, barsFor(period, range, points), formatValue, goal);

  const ml = (value: number): string => `${number(Math.round(value))} ml`;
  const water = total(data.waterMl);
  const single = period === "day";

  return [
    panel(
      "Water",
      line("Total", ml(water)),
      !single && line("Average on logged days", ml(water / Math.max(data.waterDays, 1))),
      single
        ? line("Goal reached", data.waterGoalDays > 0 ? "Yes" : "No")
        : line("Goal reached", plural(data.waterGoalDays, "day")),
      chart("Water", data.waterMl, ml, period === "year" ? undefined : data.waterGoalMl),
    ),
    panel(
      "Gym",
      single
        ? line("Went", total(data.gymDays) > 0 ? "Yes" : "No")
        : line("Days", number(total(data.gymDays))),
      line("Sets", number(total(data.gymSets))),
      line("Weight lifted", `${number(total(data.gymVolumeKg))} kg`),
      ...data.muscleGroupSets.map((group) => line(group.key, plural(group.value, "set"))),
      !single && h("h3", { textContent: "Sets" }),
      chart("Gym sets", data.gymSets, (value) => plural(value, "set")),
    ),
    panel(
      "Tasks",
      line("Finished", number(total(data.tasksDone))),
      chart("Finished tasks", data.tasksDone, (value) => plural(value, "task")),
    ),
    ...(data.habits.length === 0
      ? [panel("Habits", empty("No habits yet."))]
      : data.habits.map((habit) =>
          panel(
            habit.name,
            line("Logged", plural(total(habit.points), "time")),
            chart(habit.name, habit.points, (value) => plural(value, "time")),
          ),
        )),
  ];
}

async function about(): Promise<HTMLElement> {
  const [info, database] = await Promise.all([api.appInfo(), api.databaseHealth()]);
  return panel(
    "About",
    line("App version", info.version),
    line("Database", database.connected ? "Connected" : "Disconnected"),
    line("Database version", String(database.schemaVersion)),
  );
}
