import { api } from "../api";
import { formatDateTime, toDay, today, toInputDateTime } from "../dates";
import { button, deleteButton, empty, field, form, h, number, panel, plural } from "../ui";

export async function habitsScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const habits = await api.listHabits(today());
  const name = h("input", { type: "text", maxLength: 60, placeholder: "Habit name" });
  name.setAttribute("aria-label", "Habit name");

  return [
    h("header", { className: "title" }, h("h1", { textContent: "Habits" })),
    ...habits.map((habit) =>
      h(
        "section",
        { className: "panel habit" },
        h(
          "a",
          { href: `#habit/${habit.id}` },
          h("strong", { textContent: habit.name }),
          h("small", {
            textContent:
              habit.lastAt === null ? "Not logged yet" : `Last: ${formatDateTime(habit.lastAt)}`,
          }),
        ),
        h("span", { className: "count", textContent: `${number(habit.dayCount)} today` }),
        button(
          "Log now",
          async () => {
            await api.logHabit(habit.id, today(), Date.now());
            await refresh();
          },
          "primary",
        ),
      ),
    ),
    panel(
      "Add a habit",
      habits.length === 0 &&
        empty("Count anything you like. Each time you log it, the date and time are saved."),
      form(
        async () => {
          await api.createHabit(name.value, Date.now());
          await refresh();
        },
        "inline",
        name,
        h("button", { type: "submit", textContent: "Add" }),
      ),
    ),
  ];
}

export async function habitScreen(id: number, refresh: () => Promise<void>): Promise<Node[]> {
  const habit = await api.habitHistory(id, today());
  const when = h("input", {
    type: "datetime-local",
    value: toInputDateTime(new Date()),
    max: toInputDateTime(new Date()),
  });
  const name = h("input", { type: "text", maxLength: 60, value: habit.name });

  const figure = (value: number, label: string): HTMLElement =>
    h("div", {}, h("strong", { textContent: number(value) }), h("small", { textContent: label }));

  return [
    h(
      "header",
      { className: "title" },
      button("‹ Back", () => history.back(), "quiet"),
      h("h1", { textContent: habit.name }),
    ),
    h(
      "section",
      { className: "panel figures" },
      figure(habit.last7Days, "last 7 days"),
      figure(habit.last30Days, "last 30 days"),
      figure(habit.total, "all time"),
    ),
    panel(
      "Add an entry",
      form(
        async () => {
          const date = new Date(when.value);
          if (Number.isNaN(date.getTime())) throw new Error("Choose a date and time.");
          if (date.getTime() > Date.now()) throw new Error("Choose a time that has passed.");
          await api.logHabit(id, toDay(date), date.getTime());
          await refresh();
        },
        "inline",
        field("Date and time", when),
        h("button", { type: "submit", textContent: "Add" }),
      ),
    ),
    panel(
      "History",
      habit.entries.length === 0
        ? empty("Nothing logged yet.")
        : h(
            "ul",
            { className: "list" },
            ...habit.entries.map((entry) =>
              h(
                "li",
                { className: "row" },
                h("span", { textContent: formatDateTime(entry.occurredAt) }),
                deleteButton("entry", async () => {
                  await api.deleteHabitEntry(entry.id);
                  await refresh();
                }),
              ),
            ),
          ),
      habit.total > habit.entries.length &&
        empty(`Showing the latest ${plural(habit.entries.length, "entry", "entries")}.`),
    ),
    panel(
      "Settings",
      form(
        async () => {
          await api.renameHabit(id, name.value);
          await refresh();
        },
        "inline",
        field("Name", name),
        h("button", { type: "submit", textContent: "Rename" }),
      ),
      deleteButton(
        `${habit.name} and its history`,
        async () => {
          await api.deleteHabit(id);
          history.back();
        },
        "Delete habit and history",
      ),
    ),
  ];
}
