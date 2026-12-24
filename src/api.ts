import { invoke } from "@tauri-apps/api/core";

export interface WaterDay {
  glassMl: number;
  goalMl: number;
  totalMl: number;
  entries: { id: number; amountMl: number; occurredAt: number }[];
}

export interface Task {
  id: number;
  title: string;
  day: string;
  done: boolean;
}

export interface Today {
  water: WaterDay;
  tasks: Task[];
  gymAttended: boolean | null;
}

export interface Note {
  id: number;
  body: string;
  updatedAt: number;
}

export interface Habit {
  id: number;
  name: string;
  dayCount: number;
  lastAt: number | null;
}

export interface HabitHistory {
  id: number;
  name: string;
  total: number;
  last7Days: number;
  last30Days: number;
  entries: { id: number; occurredAt: number }[];
}

export interface Exercise {
  id: number;
  name: string;
  muscleGroup: string;
  lastReps: number | null;
  lastWeightKg: number | null;
}

export interface GymDay {
  /** Null until the question has been answered. */
  attended: boolean | null;
  muscles: string[];
  sets: { id: number; exerciseId: number; reps: number; weightKg: number }[];
  exercises: Exercise[];
  muscleGroups: string[];
}

export interface Point {
  key: string;
  value: number;
}

export interface Stats {
  waterGoalMl: number;
  waterGlassMl: number;
  waterMl: Point[];
  waterDays: number;
  waterGoalDays: number;
  gymDays: Point[];
  gymSets: Point[];
  gymVolumeKg: Point[];
  muscleGroupSets: Point[];
  tasksDone: Point[];
  habits: { name: string; points: Point[] }[];
}

export interface AppInfo {
  name: string;
  version: string;
}

export interface DatabaseHealth {
  connected: boolean;
  schemaVersion: number;
}

export interface BackupStatus {
  lastBackupAt: number | null;
  canUndoImport: boolean;
}

export interface BackupSummary {
  lastDay: string | null;
  waterEntries: number;
  gymDays: number;
  gymSets: number;
  tasks: number;
  habits: number;
  habitEntries: number;
  notes: number;
}

export const api = {
  today: (day: string) => invoke<Today>("today", { day }),
  addWater: (day: string, at: number, amountMl: number) =>
    invoke<void>("add_water", { day, at, amountMl }),
  deleteWater: (id: number) => invoke<void>("delete_water", { id }),
  setGlasses: (goalGlasses: number, glassMl: number) =>
    invoke<void>("set_glasses", { goalGlasses, glassMl }),

  addTask: (day: string, title: string) => invoke<void>("add_task", { day, title }),
  setTaskDone: (id: number, doneDay: string | null) =>
    invoke<void>("set_task_done", { id, doneDay }),
  deleteTask: (id: number) => invoke<void>("delete_task", { id }),

  listNotes: () => invoke<Note[]>("list_notes"),
  saveNote: (id: number | null, body: string, at: number) =>
    invoke<number>("save_note", { id, body, at }),
  deleteNote: (id: number) => invoke<void>("delete_note", { id }),

  listHabits: (day: string) => invoke<Habit[]>("list_habits", { day }),
  createHabit: (name: string, at: number) => invoke<void>("create_habit", { name, at }),
  renameHabit: (id: number, name: string) => invoke<void>("rename_habit", { id, name }),
  deleteHabit: (id: number) => invoke<void>("delete_habit", { id }),
  logHabit: (id: number, day: string, at: number) =>
    invoke<void>("log_habit", { id, day, at }),
  deleteHabitEntry: (id: number) => invoke<void>("delete_habit_entry", { id }),
  habitHistory: (id: number, today: string) =>
    invoke<HabitHistory>("habit_history", { id, today }),

  gymDay: (day: string) => invoke<GymDay>("gym_day", { day }),
  setGymAttended: (day: string, attended: boolean) =>
    invoke<void>("set_gym_attended", { day, attended }),
  setGymMuscles: (day: string, groups: string[]) =>
    invoke<void>("set_gym_muscles", { day, groups }),
  saveExercise: (id: number | null, name: string, muscleGroup: string) =>
    invoke<number>("save_exercise", { id, name, muscleGroup }),
  deleteExercise: (id: number) => invoke<void>("delete_exercise", { id }),
  addSet: (day: string, exerciseId: number, reps: number, weightKg: number) =>
    invoke<void>("add_set", { day, exerciseId, reps, weightKg }),
  deleteSet: (id: number) => invoke<void>("delete_set", { id }),

  stats: (start: string, end: string, group: "day" | "month") =>
    invoke<Stats>("stats", { start, end, group }),

  backupStatus: () => invoke<BackupStatus>("backup_status"),
  exportBackup: (fileName: string, at: number) =>
    invoke<boolean>("export_backup", { fileName, at }),
  chooseBackup: () => invoke<BackupSummary | null>("choose_backup"),
  restoreBackup: () => invoke<void>("restore_backup"),
  undoImport: () => invoke<void>("undo_import"),

  appInfo: () => invoke<AppInfo>("app_info"),
  databaseHealth: () => invoke<DatabaseHealth>("database_health"),
};
