import { invoke } from "@tauri-apps/api/core";

interface AppInfo {
  name: string;
  version: string;
}

interface DatabaseHealth {
  connected: boolean;
  schemaVersion: number;
  journalMode: string;
  foreignKeys: boolean;
}

type StatusState = "pending" | "ok" | "error" | "muted";

function setStatus(
  id: string,
  text: string,
  state: StatusState,
): void {
  const element = document.getElementById(id);
  if (!element) {
    return;
  }

  element.textContent = text;
  element.dataset.state = state;
}

async function loadBackendStatus(): Promise<void> {
  try {
    const info = await invoke<AppInfo>("app_info");
    setStatus("backend-status", "Connected", "ok");
    setStatus("app-version", info.version, "muted");
  } catch (error) {
    console.error("Backend health check failed:", error);
    setStatus("backend-status", "Disconnected", "error");
    setStatus("app-version", "Unavailable", "error");
  }
}

async function loadDatabaseStatus(): Promise<void> {
  try {
    const health = await invoke<DatabaseHealth>("database_health");
    if (!health.connected) {
      throw new Error("Database reported that it is not connected.");
    }

    setStatus("database-status", "Connected", "ok");
    setStatus("database-version", String(health.schemaVersion), "muted");
  } catch (error) {
    console.error("Database health check failed:", error);
    setStatus("database-status", "Disconnected", "error");
    setStatus("database-version", "Unavailable", "error");
  }
}

void Promise.all([loadBackendStatus(), loadDatabaseStatus()]);
