/** A typed time zone as an IANA id: "Asia/Jakarta" as is, a city ("jakarta", "new york") matched to its zone; null when nothing fits. */
export function resolveTimeZone(input: string): string | null {
  const v = input.trim();
  if (!v) return null;
  try {
    // Throws on an unknown zone; a bare region like "asia" is not a zone.
    return new Intl.DateTimeFormat("en-US", { timeZone: v }).resolvedOptions().timeZone;
  } catch {
    const city = v.toLowerCase().replace(/\s+/g, "_");
    return Intl.supportedValuesOf("timeZone").find((z) => z.toLowerCase().endsWith(`/${city}`)) ?? null;
  }
}
