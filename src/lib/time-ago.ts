interface LocaleStrings {
  now: string;
  minAgo: (n: number) => string;
  hourAgo: (n: number) => string;
  yesterday: string;
  days: string[];
  daysAgo: (n: number) => string;
  monthsAgo: (n: number) => string;
  yearsAgo: (n: number) => string;
}

// Arabic (MSA) relative times with the usual plural forms:
// 1 = singular, 2 = dual, 3-10 = plural, 11+ = singular accusative.
function arPlural(n: number, one: string, two: string, few: string, many: string): string {
  if (n === 1) return one;
  if (n === 2) return two;
  if (n >= 3 && n <= 10) return `${n} ${few}`;
  return `${n} ${many}`;
}

const LOCALES: Record<string, LocaleStrings> = {
  ar: {
    now: "الآن",
    minAgo: (n) => `منذ ${arPlural(n, "دقيقة", "دقيقتين", "دقائق", "دقيقة")}`,
    hourAgo: (n) => `منذ ${arPlural(n, "ساعة", "ساعتين", "ساعات", "ساعة")}`,
    yesterday: "أمس",
    days: ["الأحد", "الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت"],
    daysAgo: (n) => `منذ ${arPlural(n, "يوم", "يومين", "أيام", "يومًا")}`,
    monthsAgo: (n) => `منذ ${arPlural(n, "شهر", "شهرين", "أشهر", "شهرًا")}`,
    yearsAgo: (n) => `منذ ${arPlural(n, "سنة", "سنتين", "سنوات", "سنة")}`,
  },
  en: {
    now: "now",
    minAgo: (n) => `${n} min ago`,
    hourAgo: (n) => `${n} h ago`,
    yesterday: "yesterday",
    days: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    daysAgo: (n) => `${n} days ago`,
    monthsAgo: (n) => `${n} month${n === 1 ? "" : "s"} ago`,
    yearsAgo: (n) => `${n} year${n === 1 ? "" : "s"} ago`,
  },
};

/** Maps any app locale code to one of the two supported relative-time tables. */
export function timeAgoLocale(locale: string | null | undefined): "ar" | "en" {
  return (locale ?? "").toLowerCase().startsWith("ar") ? "ar" : "en";
}

export default function timeAgo(
  input: Date | string | number | null | undefined,
  locale: string = "en",
): string {
  if (input === null || input === undefined) return "";
  const d = input instanceof Date ? input : new Date(input);
  if (isNaN(d.getTime())) return "";

  const L = LOCALES[timeAgoLocale(locale)];
  const now = Date.now();
  const diffSec = Math.floor((now - d.getTime()) / 1000);

  if (diffSec < 0) return "";
  if (diffSec < 60) return L.now;
  if (diffSec < 3600) return L.minAgo(Math.floor(diffSec / 60));
  if (diffSec < 86400) return L.hourAgo(Math.floor(diffSec / 3600));

  const days = Math.floor(diffSec / 86400);
  if (days === 1) return L.yesterday;
  if (days < 7) return L.days[d.getDay()];
  if (days < 30) return L.daysAgo(days);
  if (days < 365) return L.monthsAgo(Math.max(1, Math.floor(days / 30)));
  return L.yearsAgo(Math.max(1, Math.floor(days / 365)));
}
