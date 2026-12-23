import { h } from "./ui";

export interface Bar {
  /** Shown under the axis. Empty labels are skipped. */
  tick: string;
  /** Full name, shown when the bar is selected. */
  name: string;
  value: number;
}

/** A single-series bar chart. Tap a bar or use the arrow keys to read its value. */
export function barChart(
  title: string,
  bars: Bar[],
  format: (value: number) => string,
  goal?: number,
): HTMLElement {
  const top = Math.max(goal ?? 0, ...bars.map((bar) => bar.value));
  if (top === 0) return h("p", { className: "empty", textContent: "Nothing logged." });

  const readout = h("p", { className: "readout", textContent: "Tap a bar for its value" });
  readout.setAttribute("aria-live", "polite");

  const columns = bars.map((bar) => {
    const fill = h("i", {});
    fill.style.height = `${(bar.value / top) * 100}%`;
    return h("div", { className: "column" }, fill);
  });
  const plot = h("div", { className: "plot", tabIndex: 0 }, ...columns);
  plot.setAttribute("role", "img");
  plot.setAttribute("aria-label", `${title} bar chart. Use the arrow keys to read values.`);
  if (goal) {
    const line = h("div", { className: "goal" });
    line.style.bottom = `${(goal / top) * 100}%`;
    plot.append(line);
  }

  let selected = -1;
  const select = (index: number): void => {
    selected = Math.min(Math.max(index, 0), bars.length - 1);
    columns.forEach((column, at) => column.classList.toggle("selected", at === selected));
    readout.textContent = `${bars[selected].name}: ${format(bars[selected].value)}`;
  };
  const selectAt = (event: PointerEvent): void => {
    const box = plot.getBoundingClientRect();
    select(Math.floor(((event.clientX - box.left) / box.width) * bars.length));
  };
  plot.onpointerdown = selectAt;
  plot.onpointermove = (event) => {
    if (event.pointerType === "mouse") selectAt(event);
  };
  plot.onkeydown = (event) => {
    if (event.key === "ArrowRight") select(selected + 1);
    else if (event.key === "ArrowLeft") select(selected - 1);
    else return;
    event.preventDefault();
  };

  return h(
    "figure",
    { className: "chart" },
    readout,
    h("small", {
      className: "scale",
      textContent: goal ? `Top ${format(top)}, line at goal ${format(goal)}` : `Top ${format(top)}`,
    }),
    plot,
    h(
      "div",
      { className: "ticks", ariaHidden: "true" },
      ...bars.map((bar) => h("span", { textContent: bar.tick })),
    ),
  );
}
