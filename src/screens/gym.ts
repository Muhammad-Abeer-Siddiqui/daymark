import { api, type Exercise, type GymDay } from "../api";
import { LIBRARY, pictureFor } from "../library";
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
  plural,
  wholeNumberFrom,
} from "../ui";

type Step =
  | { name: "question" }
  | { name: "muscles" }
  | { name: "exercises"; muscle: string; exerciseId: number | null }
  | { name: "summary" };

/** Where the user is in the questions. Reset when another day is opened. */
let step: Step | null = null;
let stepDay = "";

type Go = (next: Step | null) => Promise<void>;

export async function gymScreen(refresh: () => Promise<void>): Promise<Node[]> {
  const day = selectedDay();
  const data = await api.gymDay(day);
  if (stepDay !== day) step = null;
  stepDay = day;

  const go: Go = async (next) => {
    step = next;
    await refresh();
    window.scrollTo(0, 0);
  };
  const current = step ?? firstStep(data);
  const header = dayStepper(day, (next) => {
    selectDay(next);
    void refresh();
  });

  switch (current.name) {
    case "question":
      return [header, question(day, go)];
    case "muscles":
      return [header, muscles(day, data, go)];
    case "exercises":
      return [header, ...exerciseStep(day, data, current.muscle, current.exerciseId, go, refresh)];
    case "summary":
      return [header, ...summary(data, go, refresh)];
  }
}

function firstStep(data: GymDay): Step {
  if (data.attended === null) return { name: "question" };
  if (data.attended && data.muscles.length === 0) return { name: "muscles" };
  return { name: "summary" };
}

function question(day: string, go: Go): HTMLElement {
  return h(
    "section",
    { className: "panel ask" },
    h("p", { textContent: "Did you go to the gym?" }),
    h(
      "div",
      { className: "actions even" },
      button(
        "Yes",
        async () => {
          await api.setGymAttended(day, true);
          await go({ name: "muscles" });
        },
        "primary",
      ),
      button("No", async () => {
        await api.setGymAttended(day, false);
        await go({ name: "summary" });
      }),
    ),
  );
}

function muscles(day: string, data: GymDay, go: Go): HTMLElement {
  const chosen = new Set(data.muscles);
  const next = button(
    "Next",
    async () => {
      const groups = data.muscleGroups.filter((group) => chosen.has(group));
      await api.setGymMuscles(day, groups);
      await go({ name: "exercises", muscle: groups[0], exerciseId: null });
    },
    "primary",
  );
  next.disabled = chosen.size === 0;

  return h(
    "section",
    { className: "panel ask" },
    h("p", { textContent: "Which muscles did you hit?" }),
    h(
      "div",
      { className: "chips" },
      ...data.muscleGroups.map((group) => {
        const chip = button(group, () => {
          if (!chosen.delete(group)) chosen.add(group);
          chip.setAttribute("aria-pressed", String(chosen.has(group)));
          next.disabled = chosen.size === 0;
        });
        chip.setAttribute("aria-pressed", String(chosen.has(group)));
        return chip;
      }),
    ),
    h(
      "div",
      { className: "actions even" },
      button("Back", () => go({ name: "question" })),
      next,
    ),
  );
}

function setCount(data: GymDay, exerciseId: number): number {
  return data.sets.filter((set) => set.exerciseId === exerciseId).length;
}

/** Asks for the exercises of one muscle group, then the reps and weight of each. */
function exerciseStep(
  day: string,
  data: GymDay,
  muscle: string,
  exerciseId: number | null,
  go: Go,
  refresh: () => Promise<void>,
): HTMLElement[] {
  const selected = data.exercises.find((exercise) => exercise.id === exerciseId);
  const position = data.muscles.indexOf(muscle);
  const following = data.muscles[position + 1];
  const previous = data.muscles[position - 1];
  const open = (id: number | null): Promise<void> =>
    go({ name: "exercises", muscle, exerciseId: id });

  const next = following
    ? button(
        `Next: ${following}`,
        () => go({ name: "exercises", muscle: following, exerciseId: null }),
        "primary",
      )
    : button("Finish", () => go({ name: "summary" }), "primary");
  const progress = `${muscle}  ·  ${position + 1} of ${data.muscles.length}`;

  if (selected) {
    return [
      setForm(day, data, selected, progress, refresh),
      h(
        "div",
        { className: "actions even" },
        button("Another exercise", () => open(null)),
        next,
      ),
    ];
  }
  return [
    exerciseList(data, muscle, progress, open),
    h(
      "div",
      { className: "actions even sticky" },
      button("Back", () =>
        previous
          ? go({ name: "exercises", muscle: previous, exerciseId: null })
          : go({ name: "muscles" }),
      ),
      next,
    ),
  ];
}

function exerciseList(
  data: GymDay,
  muscle: string,
  progress: string,
  open: (id: number) => Promise<void>,
): HTMLElement {
  const saved = data.exercises.filter((exercise) => exercise.muscleGroup === muscle);
  const known = new Set(data.exercises.map((exercise) => exercise.name.toLowerCase()));
  // Exercises done before come first. Built-in ones are saved the first time they are used.
  const items: { name: string; exercise: Exercise | null }[] = [
    ...saved.map((exercise) => ({ name: exercise.name, exercise })),
    ...(LIBRARY[muscle] ?? [])
      .filter((name) => !known.has(name.toLowerCase()))
      .map((name) => ({ name, exercise: null })),
  ];

  const search = h("input", { type: "search", placeholder: "Search exercises" });
  search.setAttribute("aria-label", "Search exercises");
  const list = h("ul", { className: "list" });

  const other = h("li", {});
  const showOther = (): void => {
    const row = pictureRow("Other", "Add your own exercise", null, () => {
      const name = h("input", { type: "text", maxLength: 60, value: search.value.trim() });
      other.replaceChildren(
        form(
          async () => open(await api.saveExercise(null, name.value, muscle)),
          "inline",
          field("Exercise name", name),
          h("button", { type: "submit", className: "primary", textContent: "Add" }),
        ),
      );
      name.focus();
    });
    other.replaceChildren(row);
  };

  const show = (): void => {
    const words = search.value.toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);
    const matches = items.filter(({ name }) =>
      words.every((word) => name.toLowerCase().includes(word)),
    );
    showOther();
    list.replaceChildren(
      ...matches.map(({ name, exercise }) =>
        h(
          "li",
          {},
          pictureRow(name, detail(data, exercise), pictureFor(name), async () =>
            open(exercise ? exercise.id : await api.saveExercise(null, name, muscle)),
          ),
        ),
      ),
      other,
    );
  };
  search.oninput = show;
  show();

  return h(
    "section",
    { className: "panel ask" },
    h("small", { textContent: progress }),
    h("p", { textContent: `What did you do for ${muscle.toLowerCase()}?` }),
    search,
    list,
  );
}

function detail(data: GymDay, exercise: Exercise | null): string {
  if (!exercise) return "";
  const count = setCount(data, exercise.id);
  if (count > 0) return `${plural(count, "set")} saved`;
  if (exercise.lastReps === null) return "";
  return `Last: ${load(exercise.lastReps, exercise.lastWeightKg ?? 0)}`;
}

function load(reps: number, weightKg: number): string {
  return `${plural(reps, "rep")} × ${weightKg === 0 ? "bodyweight" : `${number(weightKg)} kg`}`;
}

function pictureRow(
  name: string,
  text: string,
  picture: string | null,
  onTap: () => Promise<void> | void,
): HTMLButtonElement {
  const row = button("", onTap, "picture-row");
  row.setAttribute("aria-label", name);
  row.replaceChildren(
    h(
      "span",
      { className: "thumb" },
      picture
        ? h("img", { src: picture, alt: "", loading: "lazy" })
        : name === "Other"
          ? "+"
          : name[0].toUpperCase(),
    ),
    h("span", {}, name, text !== "" && h("small", { textContent: text })),
  );
  return row;
}

function setForm(
  day: string,
  data: GymDay,
  exercise: Exercise,
  progress: string,
  refresh: () => Promise<void>,
): HTMLElement {
  const picture = pictureFor(exercise.name);
  const reps = h("input", {
    type: "number",
    inputMode: "numeric",
    value: String(exercise.lastReps ?? ""),
  });
  const weight = h("input", {
    type: "number",
    inputMode: "decimal",
    step: "any",
    value: String(exercise.lastWeightKg ?? ""),
  });
  return h(
    "section",
    { className: "panel ask" },
    h("small", { textContent: progress }),
    h("p", { textContent: exercise.name }),
    picture !== null &&
      h("img", { className: "movement", src: picture, alt: "Start and end of the movement" }),
    setList(data, exercise, refresh),
    form(
      async () => {
        await api.addSet(
          day,
          exercise.id,
          wholeNumberFrom(reps, "the reps"),
          numberFrom(weight, "a weight (0 for bodyweight)"),
        );
        await refresh();
      },
      "stack",
      h("div", { className: "pair" }, field("Reps", reps), field("Weight (kg)", weight)),
      h("button", {
        type: "submit",
        className: "primary",
        textContent: `Save set ${setCount(data, exercise.id) + 1}`,
      }),
    ),
  );
}

function setList(
  data: GymDay,
  exercise: Exercise,
  refresh: () => Promise<void>,
): HTMLElement {
  return h(
    "ul",
    { className: "list" },
    ...data.sets
      .filter((set) => set.exerciseId === exercise.id)
      .map((set, index) =>
        h(
          "li",
          { className: "row" },
          h("span", {
            textContent: `${index + 1}.  ${load(set.reps, set.weightKg)}`,
          }),
          deleteButton("set", async () => {
            await api.deleteSet(set.id);
            await refresh();
          }),
        ),
      ),
  );
}

function summary(data: GymDay, go: Go, refresh: () => Promise<void>): HTMLElement[] {
  const answer = panel(
    "Gym",
    h(
      "div",
      { className: "row" },
      h("span", { textContent: data.attended ? "Went to the gym" : "Did not go" }),
      button("Change", () => go({ name: "question" }), "quiet"),
    ),
    !!data.attended &&
      h(
        "div",
        { className: "row" },
        h("span", { textContent: data.muscles.join(", ") }),
        button("Edit", () => go({ name: "muscles" }), "quiet"),
      ),
  );
  if (!data.attended) return [answer];

  return [
    answer,
    ...data.muscles.map((muscle) => {
      const done = data.exercises.filter(
        (exercise) => exercise.muscleGroup === muscle && setCount(data, exercise.id) > 0,
      );
      return panel(
        muscle,
        ...(done.length === 0
          ? [empty("No sets yet.")]
          : done.flatMap((exercise) => [
              h("h3", { textContent: exercise.name }),
              setList(data, exercise, refresh),
            ])),
        button("Add sets", () =>
          go({ name: "exercises", muscle, exerciseId: done.length === 1 ? done[0].id : null }),
        ),
      );
    }),
    ...(data.exercises.length > 0 ? [exercises(data, refresh)] : []),
  ];
}

/** Renaming, moving and deleting saved exercises. */
function exercises(data: GymDay, refresh: () => Promise<void>): HTMLElement {
  return h(
    "details",
    { className: "panel" },
    h("summary", { textContent: "Edit exercises" }),
    h(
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
  );
}

function exerciseForm(
  muscleGroups: string[],
  exercise: Exercise,
  refresh: () => Promise<void>,
): HTMLFormElement {
  const name = h("input", { type: "text", maxLength: 60, value: exercise.name });
  const group = h(
    "select",
    {},
    ...muscleGroups.map((item) => h("option", { value: item, textContent: item })),
  );
  group.value = exercise.muscleGroup;

  return form(
    async () => {
      await api.saveExercise(exercise.id, name.value, group.value);
      await refresh();
    },
    "stack",
    h("div", { className: "pair" }, field("Name", name), field("Muscle group", group)),
    h("button", { type: "submit", textContent: "Save" }),
  );
}
