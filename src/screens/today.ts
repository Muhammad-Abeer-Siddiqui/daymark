import { api, type Task, type WaterDay } from "../api";
import { formatDay, formatTime, nowOn } from "../dates";
import { selectDay, selectedDay } from "../state";
import {
  attempt,
  button,
  dayStepper,
  deleteButton,
  empty,
  field,
  form,
  h,
  number,
  panel,
  plural,
  wholeNumberFrom,
} from "../ui";

export async function todayScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const day = selectedDay();
  const data = await api.today(day);
  return [
    dayStepper(day, (next) => {
      selectDay(next);
      void refresh();
    }),
    water(day, data.water, refresh),
    tasks(day, data.tasks, refresh),
    panel(
      "Gym",
      h(
        "div",
        { className: "row" },
        h("span", { textContent: data.gymAttended ? "Went to the gym" : "No gym visit logged" }),
        data.gymAttended
          ? h("a", { className: "button quiet", href: "#gym", textContent: "Open log" })
          : button("Mark as went", async () => {
              await api.setGymAttended(day, true);
              await refresh();
            }),
      ),
    ),
  ];
}

function water(day: string, data: WaterDay, refresh: () => Promise<void>): HTMLElement {
  const add = async (amount: number): Promise<void> => {
    await api.addWater(day, nowOn(day), amount);
    await refresh();
  };
  const amount = h("input", { type: "number", inputMode: "numeric", placeholder: "Other ml" });
  amount.setAttribute("aria-label", "Water amount in ml");
  const goal = h("input", { type: "number", inputMode: "numeric", value: String(data.goalMl) });

  const progress = h("progress", { max: data.goalMl, value: Math.min(data.totalMl, data.goalMl) });
  progress.setAttribute("aria-label", "Water goal progress");

  return panel(
    "Water",
    h(
      "p",
      { className: "figure" },
      h("strong", { textContent: `${number(data.totalMl)} ml` }),
      h("span", { textContent: ` of ${number(data.goalMl)} ml` }),
    ),
    progress,
    h(
      "div",
      { className: "actions" },
      button("+250 ml", () => add(250), "primary"),
      button("+500 ml", () => add(500), "primary"),
    ),
    form(
      () => add(wholeNumberFrom(amount, "an amount in ml")),
      "inline",
      amount,
      h("button", { type: "submit", textContent: "Add" }),
    ),
    h(
      "details",
      {},
      h("summary", { textContent: `${plural(data.entries.length, "entry", "entries")} and goal` }),
      h(
        "ul",
        { className: "list" },
        ...data.entries.map((entry) =>
          h(
            "li",
            { className: "row" },
            h("span", {
              textContent: `${formatTime(entry.occurredAt)}  ·  ${number(entry.amountMl)} ml`,
            }),
            deleteButton("water entry", async () => {
              await api.deleteWater(entry.id);
              await refresh();
            }),
          ),
        ),
      ),
      form(
        async () => {
          await api.setWaterGoal(wholeNumberFrom(goal, "a goal in ml"));
          await refresh();
        },
        "inline",
        field("Daily goal (ml)", goal),
        h("button", { type: "submit", textContent: "Save goal" }),
      ),
    ),
  );
}

function tasks(day: string, items: Task[], refresh: () => Promise<void>): HTMLElement {
  const title = h("input", { type: "text", maxLength: 200, placeholder: "New task" });
  title.setAttribute("aria-label", "New task");

  return panel(
    "Tasks",
    items.length === 0
      ? empty("No tasks for this day.")
      : h(
          "ul",
          { className: "list" },
          ...items.map((task) => {
            const box = h("input", { type: "checkbox", checked: task.done });
            box.onchange = () => {
              void attempt(async () => {
                await api.setTaskDone(task.id, box.checked ? day : null);
                await refresh();
              });
            };
            return h(
              "li",
              { className: "row" },
              h(
                "label",
                { className: task.done ? "check done" : "check" },
                box,
                h(
                  "span",
                  {},
                  task.title,
                  task.day < day &&
                    h("small", { textContent: `From ${formatDay(task.day)}` }),
                ),
              ),
              deleteButton(`task ${task.title}`, async () => {
                await api.deleteTask(task.id);
                await refresh();
              }),
            );
          }),
        ),
    form(
      async () => {
        await api.addTask(day, title.value);
        await refresh();
      },
      "inline",
      title,
      h("button", { type: "submit", textContent: "Add" }),
    ),
  );
}
