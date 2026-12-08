// Pure decisions behind the BMKG earthquake rule and the 20-20-20 eye-break rule (AutomationEngine).

export interface Quake {
  /** BMKG's own timestamp (ISO, UTC): also the dedupe key. */
  id: string;
  magnitude: number;
  depth: string;
  region: string;
  time: string;
  potential: string;
  distanceKm: number;
}

export interface QuakeRuleLike {
  enabled: boolean;
  minMagnitude: number;
  radiusKm: number;
}

/** Strong enough, close enough and recent (a quake from before Jevallene started never pops up late). */
export function quakeWorthAlert(q: Quake | null, rule: QuakeRuleLike | undefined, now: number): boolean {
  if (!q || !rule?.enabled) return false;
  const at = Date.parse(q.id);
  return q.magnitude >= rule.minMagnitude && q.distanceKm <= rule.radiusKm && Number.isFinite(at) && now - at < 2 * 3_600_000;
}

/** Idle this long resets the eye-break count (away from the screen is already a break). */
export const EYE_IDLE_RESET_MS = 5 * 60_000;

/** One minute tick of the eye-break rule: active minutes so far -> next count, and whether to remind now. */
export function eyeStep(active: number, idleMs: number, minutes: number): { active: number; fire: boolean } {
  if (idleMs >= EYE_IDLE_RESET_MS) return { active: 0, fire: false };
  const next = active + 1;
  return next >= minutes ? { active: 0, fire: true } : { active: next, fire: false };
}
