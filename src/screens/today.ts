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
    gym(day, data.gymAttended, refresh),
  ];
}

function gym(
  day: string,
  attended: boolean | null,
  refresh: () => Promise<void>,
): HTMLElement {
  if (attended === null) {
    return panel(
      "Gym",
      h("p", { textContent: "Did you go to the gym?" }),
      h(
        "div",
        { className: "actions even" },
        button("Yes", async () => {
          await api.setGymAttended(day, true);
          location.hash = "gym";
        }),
        button("No", async () => {
          await api.setGymAttended(day, false);
          await refresh();
        }),
      ),
    );
  }
  return panel(
    "Gym",
    h(
      "div",
      { className: "row" },
      h("span", { textContent: attended ? "Went to the gym" : "Did not go" }),
      h("a", { className: "button quiet", href: "#gym", textContent: attended ? "Open" : "Change" }),
    ),
  );
}

function water(day: string, data: WaterDay, refresh: () => Promise<void>): HTMLElement {
  const glasses = (ml: number): number => ml / data.glassMl;
  const goal = h("input", {
    type: "number",
    inputMode: "numeric",
    value: String(glasses(data.goalMl)),
  });
  const size = h("input", { type: "number", inputMode: "numeric", value: String(data.glassMl) });
  const remove = async (id: number): Promise<void> => {
    await api.deleteWater(id);
    await refresh();
  };

  const progress = h("progress", { max: data.goalMl, value: Math.min(data.totalMl, data.goalMl) });
  progress.setAttribute("aria-label", "Water goal progress");
  const undo = button("Undo last", () => remove(data.entries[0].id));
  undo.disabled = data.entries.length === 0;

  return panel(
    "Water",
    h(
      "p",
      { className: "figure" },
      h("strong", { textContent: number(glasses(data.totalMl)) }),
      h("span", { textContent: ` of ${plural(glasses(data.goalMl), "glass", "glasses")}` }),
    ),
    progress,
    h(
      "div",
      { className: "actions" },
      button(
        "Add a glass",
        async () => {
          await api.addWater(day, nowOn(day), data.glassMl);
          await refresh();
        },
        "primary",
      ),
      undo,
    ),
    h(
      "details",
      {},
      h("summary", { textContent: "Times, goal and glass size" }),
      h(
        "ul",
        { className: "list" },
        ...data.entries.map((entry) =>
          h(
            "li",
            { className: "row" },
            h("span", {
              textContent: `${formatTime(entry.occurredAt)}  ·  ${plural(
                glasses(entry.amountMl),
                "glass",
                "glasses",
              )}`,
            }),
            deleteButton("water entry", () => remove(entry.id)),
          ),
        ),
      ),
      form(
        async () => {
          await api.setGlasses(
            wholeNumberFrom(goal, "a goal in glasses"),
            wholeNumberFrom(size, "a glass size in ml"),
          );
          await refresh();
        },
        "stack",
        h(
          "div",
          { className: "pair" },
          field("Glasses a day", goal),
          field("One glass (ml)", size),
        ),
        h("button", { type: "submit", textContent: "Save" }),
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
