import type { Point } from "./api";
import { h } from "./ui";

export interface Series {
  name: string;
  points: Point[];
  format: (value: number) => string;
}

/** One day or month along the bottom of the graph. */
export interface Slot {
  key: string;
  /** Shown under the axis. Empty labels are skipped. */
  tick: string;
  name: string;
  future: boolean;
}

// Checked for colour-blind separation and contrast against the panel colour.
const COLORS = [
  "#338ced",
  "#e76624",
  "#00a888",
  "#d28e05",
  "#e24d8b",
  "#0aac23",
  "#9887ef",
  "#eb6263",
];

const WIDTH = 328;
const HEIGHT = 180;
const TOP = 8;
const BOTTOM = HEIGHT - 20;

function svg(tag: string, attributes: Record<string, string | number>): SVGElement {
  const element = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, String(value));
  }
  return element;
}

/**
 * Draws everything on one graph as stacked blocks, one colour each. Units differ (glasses,
 * sets, times), so a full-height block means that series' best day or month. The legend
 * shows the real numbers.
 */
export function combinedChart(series: Series[], slots: Slot[], unit: string): HTMLElement {
  const width = WIDTH / slots.length;
  const barWidth = Math.min(width - 2, 28);
  const lastSlot = slots.filter((slot) => !slot.future).length - 1;

  const rows = series.map((item, index) => {
    const byKey = new Map(item.points.map((point) => [point.key, point.value]));
    const values = slots.map((slot) => byKey.get(slot.key) ?? 0);
    return {
      ...item,
      values,
      best: Math.max(...values),
      total: values.reduce((sum, value) => sum + value, 0),
      color: COLORS[index] as string | undefined,
      amount: h("span", {}),
    };
  });
  const drawn = rows.filter((row) => row.best > 0 && row.color);

  const chart = svg("svg", { viewBox: `0 0 ${WIDTH} ${HEIGHT}`, tabindex: 0, role: "img" });
  chart.setAttribute("aria-label", "Graph of everything you track. Use the arrow keys to read it.");
  const highlight = svg("rect", { class: "cursor", y: TOP, width, height: BOTTOM - TOP });
  const blocks = svg("g", {});
  chart.append(highlight, blocks);
  chart.append(svg("line", { class: "base", x1: 0, x2: WIDTH, y1: BOTTOM, y2: BOTTOM }));
  slots.forEach((slot, index) => {
    if (slot.tick === "") return;
    const label = svg("text", { x: width * (index + 0.5), y: HEIGHT - 4 });
    label.textContent = slot.tick;
    chart.append(label);
  });

  let isolated: (typeof rows)[number] | null = null;
  const draw = (): void => {
    const shown = isolated ? [isolated] : drawn;
    const full = (BOTTOM - TOP) / Math.max(shown.length, 1);
    const bars: SVGElement[] = [];
    slots.forEach((_, at) => {
      let bottom = BOTTOM;
      for (const row of shown) {
        if (row.values[at] === 0) continue;
        const height = Math.max((row.values[at] / row.best) * full, 4);
        bars.push(
          svg("rect", {
            x: width * at + (width - barWidth) / 2,
            y: bottom - height,
            width: barWidth,
            height: height - 1.5,
            rx: Math.min(2, barWidth / 4),
            fill: row.color ?? "",
          }),
        );
        bottom -= height;
      }
    });
    blocks.replaceChildren(...bars);
  };

  const readout = h("p", { className: "readout" });
  readout.setAttribute("aria-live", "polite");
  let selected = -1;
  const select = (index: number): void => {
    selected = Math.min(index, lastSlot);
    highlight.setAttribute("x", String(width * Math.max(selected, 0)));
    highlight.setAttribute("visibility", selected < 0 ? "hidden" : "visible");
    readout.textContent = selected < 0 ? "Total" : slots[selected].name;
    for (const row of rows) {
      row.amount.textContent = row.format(selected < 0 ? row.total : row.values[selected]);
    }
  };
  chart.addEventListener("click", (event) => {
    const box = chart.getBoundingClientRect();
    const position = ((event as MouseEvent).clientX - box.left) / box.width;
    const slot = Math.min(Math.floor(position * slots.length), lastSlot);
    // Tapping the selected day again goes back to the totals.
    select(slot === selected ? -1 : slot);
  });
  chart.addEventListener("keydown", (event) => {
    const key = (event as KeyboardEvent).key;
    if (key === "ArrowRight") select(selected + 1);
    else if (key === "ArrowLeft") select(Math.max(selected - 1, -1));
    else return;
    event.preventDefault();
  });

  const legend = rows.map((row) => {
    const swatch = h("span", { className: "swatch" });
    if (row.color) swatch.style.background = row.color;
    const item = h(
      "button",
      {
        type: "button",
        disabled: !drawn.includes(row),
        onclick: () => {
          isolated = isolated === row ? null : row;
          legend.forEach((other, at) =>
            other.setAttribute("aria-pressed", String(rows[at] === isolated)),
          );
          draw();
        },
      },
      swatch,
      h("span", { className: "name", textContent: row.name }),
      row.amount,
    );
    item.setAttribute("aria-pressed", "false");
    return item;
  });

  select(-1);
  draw();
  return h(
    "div",
    { className: "chart" },
    chart as unknown as HTMLElement,
    readout,
    h("div", { className: "legend" }, ...legend),
    h("small", {
      textContent:
        `Tap the graph to see one ${unit}, or a name to see it alone. ` +
        `The taller a block, the closer it is to your best ${unit} for that thing.` +
        (rows.length > COLORS.length ? ` The graph draws the first ${COLORS.length}.` : ""),
    }),
  );
}
