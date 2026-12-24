import { api, type Point, type Stats } from "../api";
import { monthCalendar, monthGrid, weekday, yearCalendar } from "../calendar";
import { barChart, COLORS, type Series, type Slot } from "../chart";
import { addDays, format, formatDay, fromDay, toDay, today } from "../dates";
import { button, empty, h, number, panel, plural, stepper } from "../ui";
import { backupPanel } from "./backup";

type Period = "day" | "week" | "month" | "year";
type Topic = "all" | "water" | "gym" | "tasks" | "habits";

const PERIODS: Period[] = ["day", "week", "month", "year"];
const TOPICS: Topic[] = ["all", "water", "gym", "tasks", "habits"];
let topic: Topic = "all";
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
      const start = addDays(day, -weekday(day));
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

/** The days or months along the bottom of the graph. */
function slotsFor(kind: Period, range: Range): Slot[] {
  if (kind === "year") {
    return Array.from({ length: 12 }, (_, month) => {
      const key = `${range.start.slice(0, 4)}-${String(month + 1).padStart(2, "0")}`;
      const date = fromDay(`${key}-01`);
      return {
        key,
        tick: format(date, { month: "narrow" }),
        name: format(date, { month: "long" }),
        future: key > today().slice(0, 7),
      };
    });
  }
  const slots: Slot[] = [];
  for (let day = range.start; day <= range.end; day = addDays(day, 1)) {
    const date = fromDay(day);
    const number = date.getDate();
    const monthTick = number === 1 || number % 5 === 0 ? String(number) : "";
    slots.push({
      key: day,
      tick: kind === "week" ? format(date, { weekday: "short" }) : monthTick,
      name: format(date, { weekday: "short", day: "numeric", month: "short" }),
      future: day > today(),
    });
  }
  return slots;
}

const total = (points: Point[]): number =>
  points.reduce((sum, point) => sum + point.value, 0);

function choices<T extends string>(
  items: T[],
  current: T,
  label: string,
  onChoose: (item: T) => Promise<void>,
): HTMLElement {
  const group = h(
    "div",
    { className: "segments" },
    ...items.map((item) => {
      const element = button(item[0].toUpperCase() + item.slice(1), () => onChoose(item));
      element.setAttribute("aria-pressed", String(item === current));
      return element;
    }),
  );
  group.setAttribute("role", "group");
  group.setAttribute("aria-label", label);
  return group;
}

export async function statsScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const range = rangeFor(period, anchor);
  const shown = period === "year" ? range : monthGrid(anchor);
  const [data, days] = await Promise.all([
    api.stats(range.start, range.end, period === "year" ? "month" : "day"),
    api.stats(shown.start, shown.end, "day"),
  ]);
  const move = (day: string): Promise<void> => {
    anchor = day > today() ? today() : day;
    return refresh();
  };

  return [
    choices(TOPICS, topic, "What to show", (item) => {
      topic = item;
      return refresh();
    }),
    choices(PERIODS, period, "Period", (item) => {
      period = item;
      return refresh();
    }),
    stepper(
      range.label,
      () => void move(range.previous),
      range.next <= today() ? () => void move(range.next) : null,
    ),
    graph(data, range),
    calendar(seriesFor(days), range, move),
    ...details(data),
    await backupPanel(refresh),
    await about(),
  ];
}

/** The chosen topic's series. Each one keeps its colour on every screen. */
function seriesFor(data: Stats): Series[] {
  const all: (Series & { topic: Topic })[] = [
    {
      topic: "water",
      name: "Water",
      color: COLORS[0],
      points: data.waterMl.map(({ key, value }) => ({ key, value: value / data.waterGlassMl })),
      format: glasses,
    },
    {
      topic: "gym",
      name: "Gym",
      color: COLORS[1],
      points: data.gymSets,
      visits: new Set(data.gymDays.map((point) => point.key)),
      format: (value) => plural(value, "set"),
    },
    {
      topic: "tasks",
      name: "Tasks",
      color: COLORS[2],
      points: data.tasksDone,
      format: (value) => plural(value, "task"),
    },
    ...data.habits.map((habit, index) => ({
      topic: "habits" as const,
      name: habit.name,
      // The habits screen has three more colours free, as water, gym and tasks are not on it.
      color: COLORS[index + 3] ?? (topic === "habits" ? COLORS[index - 5] : undefined),
      points: habit.points,
      format: (value: number) => plural(value, "time"),
    })),
  ];
  return topic === "all" ? all : all.filter((item) => item.topic === topic);
}

function glasses(value: number): string {
  return plural(value, "glass", "glasses");
}

function title(): string {
  return topic === "all" ? "Everything" : topic[0].toUpperCase() + topic.slice(1);
}

function graph(data: Stats, range: Range): HTMLElement {
  const series = seriesFor(data);
  if (series.length === 0) return panel(title(), empty("Add a habit to see it here."));
  if (period === "day") {
    return panel(
      title(),
      ...series.map((item) => line(item.name, item.format(total(item.points)))),
    );
  }
  const goal =
    topic === "water" && period !== "year" ? data.waterGoalMl / data.waterGlassMl : undefined;
  return panel(
    title(),
    barChart(series, slotsFor(period, range), period === "year" ? "month" : "day", goal),
  );
}

function calendar(
  series: Series[],
  range: Range,
  move: (day: string) => Promise<void>,
): Node {
  if (series.length === 0) return document.createTextNode("");
  if (period === "year") {
    return panel(
      `Calendar ${range.label}`,
      yearCalendar(range.start.slice(0, 4), series, (month) => {
        period = "month";
        void move(month);
      }),
      h("small", {
        textContent:
          series.length === 1
            ? "Brighter days had more. Tap a month to open it."
            : "Brighter days had more different things done. Tap a month to open it.",
      }),
    );
  }

  const bounds = period === "day" ? rangeFor("month", anchor) : range;
  const holder = h("div", {});
  const about = h("div", {});
  let latest = 0;
  const show = async (selected: string | null): Promise<void> => {
    holder.replaceChildren(
      monthCalendar(anchor, {
        series,
        start: bounds.start,
        end: bounds.end,
        selected,
        onDay: (day) => void (period === "day" ? move(day) : show(day)),
      }),
    );
    const call = ++latest;
    const lines = selected === null ? [] : await dayLines(series, selected);
    if (call === latest) about.replaceChildren(...lines);
  };
  void show(period === "day" ? range.start : null);

  return panel(
    format(fromDay(anchor), { month: "long", year: "numeric" }),
    holder,
    about,
    period !== "day" && h("small", { textContent: "Tap a day to see what you did." }),
  );
}

/** What was done on one day of the calendar. */
async function dayLines(series: Series[], day: string): Promise<HTMLElement[]> {
  const lines = series.flatMap((item) => {
    const value = item.points.find((point) => point.key === day)?.value ?? 0;
    if (value > 0) return [line(item.name, item.format(value))];
    return item.visits?.has(day) ? [line(item.name, "Went")] : [];
  });

  if (topic === "gym") {
    const gym = await api.gymDay(day);
    lines.length = 0;
    if (gym.attended) lines.push(line("Went to the gym", gym.muscles.join(", ")));
    for (const exercise of gym.exercises) {
      const count = gym.sets.filter((set) => set.exerciseId === exercise.id).length;
      if (count > 0) lines.push(line(exercise.name, plural(count, "set")));
    }
    if (gym.attended === false) lines.push(line("Did not go", ""));
  }
  return [
    h("h3", { textContent: formatDay(day) }),
    ...(lines.length > 0 ? lines : [empty("Nothing logged.")]),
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

/** Extra figures for the topics that have them. */
function details(data: Stats): HTMLElement[] {
  const single = period === "day";
  if (topic === "water") {
    const average = total(data.waterMl) / data.waterGlassMl / Math.max(data.waterDays, 1);
    return [
      panel(
        "Summary",
        !single && line("Average on logged days", glasses(average)),
        single
          ? line("Goal reached", data.waterGoalDays > 0 ? "Yes" : "No")
          : line("Goal reached", plural(data.waterGoalDays, "day")),
      ),
    ];
  }
  if (topic === "gym") {
    return [
      panel(
        "Summary",
        single
          ? line("Went", total(data.gymDays) > 0 ? "Yes" : "No")
          : line("Days at the gym", number(total(data.gymDays))),
        line("Weight lifted", `${number(total(data.gymVolumeKg))} kg`),
        ...data.muscleGroupSets.map((group) => line(group.key, plural(group.value, "set"))),
      ),
    ];
  }
  return [];
}

async function about(): Promise<HTMLElement> {
  const [info, database] = await Promise.all([api.appInfo(), api.databaseHealth()]);
  return panel(
    "About",
    line("App version", info.version),
    line("Database", database.connected ? "Connected" : "Disconnected"),
    line("Database version", String(database.schemaVersion)),
    h("small", {
      textContent:
        "Exercise drawings by Everkinetic (github.com/everkinetic/data), CC BY-SA 4.0, " +
        "cropped and resized.",
    }),
  );
}
