import { today } from "./dates";

/** The day shown on the Today and Gym screens. */
let selected = today();
let followingToday = true;

export function selectedDay(): string {
  if (followingToday) selected = today();
  return selected;
}

export function selectDay(day: string): void {
  selected = day;
  followingToday = day === today();
}
