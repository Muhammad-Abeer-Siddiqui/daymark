#!/usr/bin/env bash
# Installs the release APK on an emulator, logs water, reopens the app and checks it was kept.
set -euo pipefail
apk="$1"
package=com.daymark.personal
screen=""

read_screen() {
  adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 1
  screen=$(adb shell cat /sdcard/ui.xml | sed 's/></>\n</g')
}

fail() {
  echo "$1"
  grep -oE '(text|content-desc)="[^"]+"' <<< "$screen" || echo "no screen text"
  adb logcat -d | grep -iE 'daymark|chromium|AndroidRuntime|RustStdoutStderr' | tail -60
  exit 1
}

# Waits until an element's text matches the pattern exactly.
wait_for() {
  for _ in $(seq 1 25); do
    if read_screen && grep -qE "(text|content-desc)=\"($1)\"" <<< "$screen"; then
      echo "Found: $1"
      return 0
    fi
    sleep 2
  done
  fail "Did not find: $1"
}

tap_bounds() {
  local left top right bottom
  read -r left top right bottom <<< "$(grep -oE 'bounds="[^"]+"' <<< "$1" | grep -oE '[0-9]+' | tr '\n' ' ')"
  adb shell input tap $(((left + right) / 2)) $(((top + bottom) / 2))
}

tap() {
  wait_for "$1"
  tap_bounds "$(grep -E "(text|content-desc)=\"($1)\"" <<< "$screen" | tail -1)"
}

# Taps the text box at the given position on screen, counting from 1.
tap_input() {
  local box=""
  for _ in $(seq 1 10); do
    read_screen && box=$(grep 'class="android.widget.EditText"' <<< "$screen" | sed -n "$1p")
    if [ -n "$box" ]; then
      tap_bounds "$box"
      return 0
    fi
    sleep 2
  done
  fail "Did not find text box $1"
}

open_app() {
  adb shell am start -W -n "$package/.MainActivity" > /dev/null
}

adb install "$apk"
open_app
wait_for "0"
tap "Add a glass"
wait_for "1"

echo "Reopening the app"
adb shell am force-stop "$package"
open_app
wait_for "1"

echo "Answering the gym questions"
tap "Gym"
tap "Yes"
tap "Chest"
tap "Next"
wait_for "What did you do for chest\?"
tap_input 1
adb shell input text "bench"
tap "Bench press"
wait_for "Save set 1"
tap_input 1
adb shell input text "8"
adb shell input keyevent KEYCODE_TAB
adb shell input text "60"
adb shell input keyevent KEYCODE_ENTER
wait_for ".*8 reps.*60 kg"
tap "Finish"
wait_for "Went to the gym"

tap "Stats"
wait_for "Water 1 glass"
wait_for "Gym 1 set"
tap "Year"
wait_for "Open January"

echo "Pressing Back returns to Today"
adb shell input keyevent KEYCODE_BACK
wait_for "Add a glass"

echo "Opening the keyboard keeps the field on screen"
tap "Notes"
tap "New note"
sleep 3
adb shell input text "Hello"
wait_for "Saved"
adb shell am force-stop "$package"
open_app
tap "Notes"
wait_for "Hello.*"

scroll_down() {
  for _ in 1 2 3 4 5; do
    adb shell input swipe 500 1500 500 400 200
    sleep 1
  done
}

echo "Saving a backup"
tap "Stats"
wait_for "Week"
scroll_down
tap "Save backup"
sleep 3
tap "SAVE|Save"
wait_for "Backup saved\\."

echo "Changing data, then importing the backup"
tap "Today"
tap "Add a glass"
wait_for "2"
tap "Stats"
wait_for "Week"
scroll_down
tap "Import backup"
sleep 3
tap "daymark-backup.*"
wait_for "It has 1 water entry, 1 gym day, 1 set, 0 tasks, 0 habits, 0 habit entries, 1 note\\."
tap "Replace my data"
wait_for "Backup imported\\."
tap "Today"
wait_for "1"
echo "All launch checks passed"
