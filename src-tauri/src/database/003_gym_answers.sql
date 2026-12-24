-- A row in gym_days is now an answer to "Did you go to the gym?". Existing rows were all visits.
ALTER TABLE gym_days ADD COLUMN attended INTEGER NOT NULL DEFAULT 1 CHECK (attended IN (0, 1));

CREATE TABLE gym_day_muscles (
    day TEXT NOT NULL REFERENCES gym_days (day) ON DELETE CASCADE,
    muscle_group TEXT NOT NULL,
    PRIMARY KEY (day, muscle_group)
) WITHOUT ROWID;

INSERT INTO gym_day_muscles (day, muscle_group)
SELECT DISTINCT s.day, e.muscle_group FROM gym_sets s JOIN exercises e ON e.id = s.exercise_id;
