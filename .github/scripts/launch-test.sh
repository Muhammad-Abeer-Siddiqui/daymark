#!/usr/bin/env bash
# Installs the release APK on an emulator, opens it twice and reads the status screen.
set -euo pipefail
apk="$1"
package=com.daymark.personal

adb install "$apk"

open_and_check() {
  adb shell am start -W -n "$package/.MainActivity"
  for _ in $(seq 1 30); do
    sleep 4
    adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || continue
    screen=$(adb shell cat /sdcard/ui.xml | grep -oE '(text|content-desc)="[^"]+"' || true)
    if [ "$(grep -c '"Connected"' <<< "$screen")" -ge 2 ]; then
      echo "$1: backend and database connected"
      echo "$screen"
      return 0
    fi
  done
  echo "$1: status screen did not report two connections"
  echo "${screen:-no screen text}"
  adb logcat -d | grep -iE 'daymark|chromium|AndroidRuntime|RustStdoutStderr' | tail -60
  return 1
}

open_and_check "First launch"
adb shell am force-stop "$package"
open_and_check "Second launch"
