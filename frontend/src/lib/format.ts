// Shared date formatting and turnus grouping helpers

const DAY_NAMES = [
  "Nedeľa",
  "Pondelok",
  "Utorok",
  "Streda",
  "Štvrtok",
  "Piatok",
  "Sobota",
];

/** Parses "YYYY-MM-DD" as a local date (new Date("YYYY-MM-DD") would be UTC midnight) */
export function parseDate(isoDate: string): Date {
  const [y, m, d] = isoDate.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** "2026-01-26" -> "26.1.2026" */
export function formatDate(isoDate: string): string {
  const date = parseDate(isoDate);
  return `${date.getDate()}.${date.getMonth() + 1}.${date.getFullYear()}`;
}

/** "2026-01-26" -> "Pondelok" */
export function dayName(isoDate: string): string {
  return DAY_NAMES[parseDate(isoDate).getDay()];
}

/** "2026-01-26" -> "Pondelok, 26.1.2026" */
export function formatDateWithDay(isoDate: string): string {
  return `${dayName(isoDate)}, ${formatDate(isoDate)}`;
}

export interface TurnusGroup<T> {
  turnus: number;
  items: T[];
  /** Earliest session date in the turnus, YYYY-MM-DD */
  firstDate: string;
  /** Latest session date in the turnus, YYYY-MM-DD */
  lastDate: string;
}

/**
 * Groups items by turnus number (ascending), sorting each group by date and time.
 * The turnus date range is derived from its sessions, so nothing has to be hardcoded.
 */
export function groupByTurnus<T>(
  items: T[],
  getSession: (item: T) => { turnus: number; session_date: string; start_time: string },
): TurnusGroup<T>[] {
  const groups = new Map<number, T[]>();
  for (const item of items) {
    const turnus = getSession(item).turnus;
    if (!groups.has(turnus)) groups.set(turnus, []);
    groups.get(turnus)!.push(item);
  }

  const sortKey = (item: T) => {
    const s = getSession(item);
    return `${s.session_date} ${s.start_time}`;
  };

  return [...groups.entries()]
    .sort(([a], [b]) => a - b)
    .map(([turnus, groupItems]) => {
      const sorted = [...groupItems].sort((a, b) => sortKey(a).localeCompare(sortKey(b)));
      return {
        turnus,
        items: sorted,
        firstDate: getSession(sorted[0]).session_date,
        lastDate: getSession(sorted[sorted.length - 1]).session_date,
      };
    });
}

/** "1. turnus (26.1.2026 - 30.1.2026)" or "1. turnus (26.1.2026)" for a single day */
export function turnusLabel(group: { turnus: number; firstDate: string; lastDate: string }): string {
  const range =
    group.firstDate === group.lastDate
      ? formatDate(group.firstDate)
      : `${formatDate(group.firstDate)} - ${formatDate(group.lastDate)}`;
  return `${group.turnus}. turnus (${range})`;
}

/** Escapes text before putting it into innerHTML */
export function escapeHtml(value: unknown): string {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}
