const LOCALE = "en-GB";

/** Formats a date as the phone's local calendar day, YYYY-MM-DD. */
export function toDay(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

/** Midday avoids any date shift around daylight-saving changes. */
export function fromDay(day: string): Date {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date, 12);
}

export function today(): string {
  return toDay(new Date());
}

export function addDays(day: string, count: number): string {
  const date = fromDay(day);
  date.setDate(date.getDate() + count);
  return toDay(date);
}

/** The current time of day, placed on the given day. */
export function nowOn(day: string): number {
  const now = new Date();
  const date = fromDay(day);
  date.setHours(now.getHours(), now.getMinutes(), now.getSeconds(), now.getMilliseconds());
  return date.getTime();
}

export function formatDay(day: string): string {
  if (day === today()) return "Today";
  if (day === addDays(today(), -1)) return "Yesterday";
  const date = fromDay(day);
  const sameYear = date.getFullYear() === new Date().getFullYear();
  return date.toLocaleDateString(LOCALE, {
    weekday: "short",
    day: "numeric",
    month: "short",
    year: sameYear ? undefined : "numeric",
  });
}

export function format(date: Date, options: Intl.DateTimeFormatOptions): string {
  return date.toLocaleDateString(LOCALE, options);
}

export function formatTime(at: number): string {
  return new Date(at).toLocaleTimeString(LOCALE, { hour: "2-digit", minute: "2-digit" });
}

export function formatDateTime(at: number): string {
  return `${formatDay(toDay(new Date(at)))}, ${formatTime(at)}`;
}

/** Value for a datetime-local input. */
export function toInputDateTime(date: Date): string {
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${toDay(date)}T${hours}:${minutes}`;
}
