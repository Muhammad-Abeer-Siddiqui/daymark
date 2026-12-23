-- Times are Unix milliseconds. Days are the phone's local calendar date, YYYY-MM-DD,
-- stored with each entry so that changing time zone never moves past entries.

CREATE TABLE settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE TABLE water_entries (
    id INTEGER PRIMARY KEY,
    amount_ml INTEGER NOT NULL CHECK (amount_ml > 0),
    occurred_at INTEGER NOT NULL,
    day TEXT NOT NULL
);
CREATE INDEX water_entries_day ON water_entries (day);

CREATE TABLE tasks (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    day TEXT NOT NULL,
    done_day TEXT
);
CREATE INDEX tasks_day ON tasks (day);
CREATE INDEX tasks_done_day ON tasks (done_day);

CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE habits (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE,
    created_at INTEGER NOT NULL
);

CREATE TABLE habit_entries (
    id INTEGER PRIMARY KEY,
    habit_id INTEGER NOT NULL REFERENCES habits (id) ON DELETE CASCADE,
    occurred_at INTEGER NOT NULL,
    day TEXT NOT NULL
);
CREATE INDEX habit_entries_habit_day ON habit_entries (habit_id, day);

CREATE TABLE exercises (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE,
    muscle_group TEXT NOT NULL
);

CREATE TABLE gym_days (
    day TEXT PRIMARY KEY NOT NULL
);

CREATE TABLE gym_sets (
    id INTEGER PRIMARY KEY,
    day TEXT NOT NULL REFERENCES gym_days (day),
    exercise_id INTEGER NOT NULL REFERENCES exercises (id),
    reps INTEGER NOT NULL CHECK (reps > 0),
    weight_kg REAL NOT NULL CHECK (weight_kg >= 0)
);
CREATE INDEX gym_sets_day ON gym_sets (day);
CREATE INDEX gym_sets_exercise ON gym_sets (exercise_id);
