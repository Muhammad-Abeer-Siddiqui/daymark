import { api, type Note } from "../api";
import { formatDateTime } from "../dates";
import { button, deleteButton, empty, h, showError } from "../ui";

const SAVE_DELAY_MS = 600;

/** Saves the open note's latest text. Replaced each time an editor opens. */
let flush: () => Promise<void> = async () => {};

export function saveOpenNote(): Promise<void> {
  return flush();
}

export async function notesScreen(): Promise<Node[]> {
  const notes = await api.listNotes();
  const list = h("div", {});
  const search = h("input", { type: "search", placeholder: "Search notes" });
  search.setAttribute("aria-label", "Search notes");

  const show = (): void => {
    const text = search.value.trim().toLowerCase();
    const matches = notes.filter((note) => note.body.toLowerCase().includes(text));
    list.replaceChildren(
      ...(matches.length > 0
        ? matches.map(card)
        : [empty(notes.length === 0 ? "No notes yet." : "No notes match.")]),
    );
  };
  search.oninput = show;
  show();

  return [
    h(
      "header",
      { className: "title" },
      h("h1", { textContent: "Notes" }),
      h("a", { className: "button primary", href: "#note/new", textContent: "New note" }),
    ),
    ...(notes.length > 0 ? [search] : []),
    list,
  ];
}

function card(note: Note): HTMLElement {
  const [title, ...rest] = note.body.split("\n");
  return h(
    "a",
    { className: "panel note", href: `#note/${note.id}` },
    h("strong", { textContent: title }),
    h("span", { textContent: rest.join(" ").trim().slice(0, 120) }),
    h("small", { textContent: formatDateTime(note.updatedAt) }),
  );
}

export async function noteScreen(noteId: number | null): Promise<Node[]> {
  let id = noteId;
  const note = id === null ? null : (await api.listNotes()).find((item) => item.id === id);
  if (note === undefined) throw new Error("That note no longer exists.");

  const status = h("small", { textContent: note ? "Saved" : "Saves as you type" });
  const text = h("textarea", {
    className: "editor",
    value: note?.body ?? "",
    maxLength: 20_000,
    placeholder: "Write a note",
  });
  text.setAttribute("aria-label", "Note");

  let saved = text.value;
  let timer = 0;
  let deleted = false;
  let queue: Promise<void> = Promise.resolve();

  // Saves run one after another, so a new note is only ever created once.
  const save = (): Promise<void> => {
    window.clearTimeout(timer);
    queue = queue.then(async () => {
      const body = text.value;
      if (deleted || body === saved || body.trim() === "") return;
      try {
        id = await api.saveNote(id, body, Date.now());
        saved = body;
        status.textContent = text.value === body ? "Saved" : "Saving…";
      } catch (error) {
        status.textContent = "Not saved";
        showError(error);
      }
    });
    return queue;
  };
  flush = save;

  text.oninput = () => {
    status.textContent = text.value.trim() === "" ? "Empty notes are not saved" : "Saving…";
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void save(), SAVE_DELAY_MS);
  };

  if (note === null) requestAnimationFrame(() => text.focus());

  return [
    h(
      "header",
      { className: "title" },
      button("‹ Back", () => history.back(), "quiet"),
      status,
      deleteButton("note", async () => {
        deleted = true;
        window.clearTimeout(timer);
        await queue;
        if (id !== null) await api.deleteNote(id);
        history.back();
      }),
    ),
    text,
  ];
}
