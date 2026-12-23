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

tap() {
  wait_for "$1"
  local bounds
  bounds=$(grep -E "(text|content-desc)=\"($1)\"" <<< "$screen" | tail -1 |
    grep -oE 'bounds="[^"]+"' | grep -oE '[0-9]+' | tr '\n' ' ')
  read -r left top right bottom <<< "$bounds"
  adb shell input tap $(((left + right) / 2)) $(((top + bottom) / 2))
}

open_app() {
  adb shell am start -W -n "$package/.MainActivity" > /dev/null
}

adb install "$apk"
open_app
wait_for "0 ml"
tap '\+250 ml'
wait_for "250 ml"

echo "Reopening the app"
adb shell am force-stop "$package"
open_app
wait_for "250 ml"

tap "Stats"
wait_for "Week"
tap "Day"
wait_for "Goal reached"

echo "Pressing Back returns to Today"
adb shell input keyevent KEYCODE_BACK
wait_for '\+250 ml'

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
echo "All launch checks passed"
