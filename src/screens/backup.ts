import { api, type BackupStatus, type BackupSummary } from "../api";
import { formatDateTime, formatDay, today } from "../dates";
import { button, deleteButton, h, panel, plural } from "../ui";

/** Shown once after an action, because the screen is rebuilt when data changes. */
let message = "";

export async function backupPanel(refresh: () => Promise<void>): Promise<HTMLElement> {
  const status = await api.backupStatus();
  const holder = h("div", {});
  const showActions = (): void => holder.replaceChildren(...actions(status, holder, refresh));
  showActions();
  return panel("Backup", holder);
}

function actions(
  status: BackupStatus,
  holder: HTMLElement,
  refresh: () => Promise<void>,
): HTMLElement[] {
  const result = h("p", { className: "notice", textContent: message, hidden: message === "" });
  result.setAttribute("role", "status");
  message = "";

  const items = [
    result,
    h("p", {
      textContent:
        status.lastBackupAt === null
          ? "You have not saved a backup yet."
          : `Last saved: ${formatDateTime(status.lastBackupAt)}`,
    }),
    h(
      "div",
      { className: "actions even" },
      button(
        "Save backup",
        async () => {
          if (!(await api.exportBackup(`daymark-backup-${today()}.db`, Date.now()))) return;
          message = "Backup saved.";
          await refresh();
        },
        "primary",
      ),
      button("Import backup", async () => {
        const summary = await api.chooseBackup();
        if (summary) {
          holder.replaceChildren(
            ...confirmation(summary, refresh, () =>
              holder.replaceChildren(...actions(status, holder, refresh)),
            ),
          );
        }
      }),
    ),
    h("small", {
      textContent:
        "The file holds everything, including your habits and notes, and has no password. " +
        "Keep it somewhere private, and not only on this phone.",
    }),
  ];
  if (status.canUndoImport) {
    items.push(
      deleteButton(
        "the imported data and go back",
        async () => {
          await api.undoImport();
          message = "Your data from before the import is back.";
          await refresh();
        },
        "Undo last import",
      ),
    );
  }
  return items;
}

function confirmation(
  summary: BackupSummary,
  refresh: () => Promise<void>,
  cancel: () => void,
): HTMLElement[] {
  const contents = [
    plural(summary.waterEntries, "water entry", "water entries"),
    plural(summary.gymDays, "gym day"),
    plural(summary.gymSets, "set"),
    plural(summary.tasks, "task"),
    plural(summary.habits, "habit"),
    plural(summary.habitEntries, "habit entry", "habit entries"),
    plural(summary.notes, "note"),
  ];
  return [
    h("h3", { textContent: "Replace everything with this backup?" }),
    h("p", { textContent: `It has ${contents.join(", ")}.` }),
    h("p", {
      textContent:
        summary.lastDay === null
          ? "It has no dated entries."
          : `Its latest entry is from ${formatDay(summary.lastDay)}.`,
    }),
    h(
      "div",
      { className: "actions even" },
      button("Cancel", cancel),
      button(
        "Replace my data",
        async () => {
          await api.restoreBackup();
          message = "Backup imported.";
          await refresh();
        },
        "primary",
      ),
    ),
    h("small", { textContent: "You can undo this afterwards." }),
  ];
}
