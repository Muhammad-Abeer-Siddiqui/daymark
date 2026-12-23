import { today } from "./dates";
import { gymScreen } from "./screens/gym";
import { habitScreen, habitsScreen } from "./screens/habits";
import { noteScreen, notesScreen, saveOpenNote } from "./screens/notes";
import { statsScreen } from "./screens/stats";
import { todayScreen } from "./screens/today";
import { clearError, showError } from "./ui";

const screen = document.getElementById("screen") as HTMLElement;
const tabs = Array.from(document.querySelectorAll<HTMLAnchorElement>("nav a"));

let shownDay = today();
let latest = 0;

function currentRoute(): string {
  return location.hash.slice(1) || "today";
}

function build(route: string): Promise<Node[]> {
  const [name, id] = route.split("/");
  switch (name) {
    case "gym":
      return gymScreen(render);
    case "habits":
      return habitsScreen(render);
    case "habit":
      return habitScreen(Number(id), render);
    case "notes":
      return notesScreen();
    case "note":
      return noteScreen(id === "new" ? null : Number(id));
    case "stats":
      return statsScreen(render);
    default:
      return todayScreen(render);
  }
}

/** Loads the current screen. A newer call replaces an unfinished one. */
async function render(): Promise<void> {
  const call = ++latest;
  const route = currentRoute();
  shownDay = today();
  try {
    const nodes = await build(route);
    if (call !== latest) return;
    const openDetails = screen.querySelector("details")?.open ?? false;
    const sameScreen = screen.dataset.route === route;
    screen.replaceChildren(...nodes);
    screen.dataset.route = route;
    const details = screen.querySelector("details");
    if (details && sameScreen) details.open = openDetails;
    if (!sameScreen) window.scrollTo(0, 0);
  } catch (error) {
    if (call !== latest) return;
    screen.replaceChildren();
    screen.dataset.route = "";
    showError(error);
  }

  const tab = { habit: "habits", note: "notes" }[route.split("/")[0]] ?? route;
  for (const link of tabs) {
    if (link.hash === `#${tab}`) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  }
}

// Back always leads to Today, then out of the app, however many tabs were opened.
for (const link of tabs) {
  link.onclick = (event) => {
    if (currentRoute() === "today") return;
    event.preventDefault();
    location.replace(link.hash);
  };
}

window.addEventListener("hashchange", () => {
  clearError();
  void saveOpenNote().then(render);
});

document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") void saveOpenNote();
  else if (shownDay !== today() && !currentRoute().startsWith("note/")) void render();
});

void render();
