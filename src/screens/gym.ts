import { api, type Exercise, type GymDay } from "../api";
import { selectDay, selectedDay } from "../state";
import {
  button,
  dayStepper,
  deleteButton,
  empty,
  field,
  form,
  h,
  number,
  numberFrom,
  panel,
  wholeNumberFrom,
} from "../ui";

/** Kept between refreshes so several sets can be logged in a row. */
let lastExerciseId: number | null = null;

export async function gymScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const day = selectedDay();
  const data = await api.gymDay(day);
  return [
    dayStepper(day, (next) => {
      selectDay(next);
      void refresh();
    }),
    attendance(day, data, refresh),
    data.exercises.length > 0 && addSet(day, data, refresh),
    data.sets.length > 0 && sets(data, refresh),
    exercises(data, refresh),
  ].filter((node): node is HTMLElement => !!node);
}

function attendance(day: string, data: GymDay, refresh: () => Promise<void>): HTMLElement {
  const toggle = async (attended: boolean): Promise<void> => {
    await api.setGymAttended(day, attended);
    await refresh();
  };
  return panel(
    "Attendance",
    h(
      "div",
      { className: "row" },
      h("span", { textContent: data.attended ? "Went to the gym" : "No gym visit logged" }),
      data.attended
        ? data.sets.length === 0 && button("Undo", () => toggle(false), "quiet")
        : button("Mark as went", () => toggle(true)),
    ),
  );
}

function addSet(day: string, data: GymDay, refresh: () => Promise<void>): HTMLElement {
  const select = h("select", {});
  for (const group of data.muscleGroups) {
    const options = data.exercises.filter((exercise) => exercise.muscleGroup === group);
    if (options.length === 0) continue;
    select.append(
      h(
        "optgroup",
        { label: group },
        ...options.map((exercise) =>
          h("option", { value: String(exercise.id), textContent: exercise.name }),
        ),
      ),
    );
  }
  if (data.exercises.some((exercise) => exercise.id === lastExerciseId)) {
    select.value = String(lastExerciseId);
  }

  const reps = h("input", { type: "number", inputMode: "numeric" });
  const weight = h("input", { type: "number", inputMode: "decimal", step: "any" });
  const fill = (): void => {
    const exercise = data.exercises.find((item) => item.id === Number(select.value));
    reps.value = String(exercise?.lastReps ?? "");
    weight.value = String(exercise?.lastWeightKg ?? "");
  };
  select.onchange = fill;
  fill();

  return panel(
    "Add a set",
    form(
      async () => {
        lastExerciseId = Number(select.value);
        await api.addSet(
          day,
          lastExerciseId,
          wholeNumberFrom(reps, "the reps"),
          numberFrom(weight, "a weight (0 for bodyweight)"),
        );
        await refresh();
      },
      "stack",
      field("Exercise", select),
      h("div", { className: "pair" }, field("Reps", reps), field("Weight (kg)", weight)),
      h("button", { type: "submit", className: "primary", textContent: "Add set" }),
    ),
  );
}

function sets(data: GymDay, refresh: () => Promise<void>): HTMLElement {
  const groups: Node[] = [];
  for (const exercise of data.exercises) {
    const items = data.sets.filter((set) => set.exerciseId === exercise.id);
    if (items.length === 0) continue;
    groups.push(
      h("h3", { textContent: exercise.name }),
      h(
        "ul",
        { className: "list" },
        ...items.map((set, index) =>
          h(
            "li",
            { className: "row" },
            h("span", {
              textContent: `${index + 1}.  ${set.reps} × ${
                set.weightKg === 0 ? "bodyweight" : `${number(set.weightKg)} kg`
              }`,
            }),
            deleteButton("set", async () => {
              await api.deleteSet(set.id);
              await refresh();
            }),
          ),
        ),
      ),
    );
  }
  return panel("Sets", ...groups);
}

function exercises(data: GymDay, refresh: () => Promise<void>): HTMLElement {
  return panel(
    "Exercises",
    data.exercises.length === 0
      ? empty("Add your first exercise to start logging sets.")
      : h(
          "ul",
          { className: "list" },
          ...data.exercises.map((exercise) => {
            const item = h("li", {});
            const show = (): void =>
              item.replaceChildren(
                h(
                  "div",
                  { className: "row" },
                  h("span", {}, exercise.name, h("small", { textContent: exercise.muscleGroup })),
                  button(
                    "Edit",
                    () =>
                      item.replaceChildren(
                        exerciseForm(data.muscleGroups, exercise, refresh),
                        h(
                          "div",
                          { className: "actions" },
                          button("Cancel", show, "quiet"),
                          deleteButton(exercise.name, async () => {
                            await api.deleteExercise(exercise.id);
                            await refresh();
                          }),
                        ),
                      ),
                    "quiet",
                  ),
                ),
              );
            show();
            return item;
          }),
        ),
    exerciseForm(data.muscleGroups, null, refresh),
  );
}

function exerciseForm(
  muscleGroups: string[],
  exercise: Exercise | null,
  refresh: () => Promise<void>,
): HTMLFormElement {
  const name = h("input", { type: "text", maxLength: 60, value: exercise?.name ?? "" });
  const group = h(
    "select",
    {},
    ...muscleGroups.map((item) => h("option", { value: item, textContent: item })),
  );
  if (exercise) group.value = exercise.muscleGroup;

  return form(
    async () => {
      lastExerciseId = await api.saveExercise(exercise?.id ?? null, name.value, group.value);
      await refresh();
    },
    "stack",
    h(
      "div",
      { className: "pair" },
      field(exercise ? "Name" : "New exercise", name),
      field("Muscle group", group),
    ),
    h("button", { type: "submit", textContent: exercise ? "Save" : "Add exercise" }),
  );
}
