/** The Jevallene mark from innssaan.my.id: a ring whose inner stroke morphs dot → dash → bar → J and back (4.8 s loop).
 *  SVG SMIL, no JS timer. `still` (eco mode, reduced motion) shows the J only. Colour follows `currentColor`. */

const J = "M 16.5 8.5 L 16.5 15.8 C 16.5 19.5 11.2 20.5 9.6 17.2";
const FRAMES = [
  "M 14 14 L 14 14 C 14 14 14 14 14 14",
  "M 9.5 14 L 14 14 C 16 14 17.5 14 18.5 14",
  "M 14 8.5 L 14 15.5 C 14 17.5 14 18.8 14 19.6",
  J,
  J,
  "M 14 8.5 L 14 15.5 C 14 17.5 14 18.8 14 19.6",
  "M 9.5 14 L 14 14 C 16 14 17.5 14 18.5 14",
  "M 14 14 L 14 14 C 14 14 14 14 14 14",
].join(";");
const TIMES = "0;0.14;0.28;0.44;0.62;0.76;0.88;1";
const EASE = Array(7).fill("0.42 0 0.58 1").join(";");

const reducedMotion = () => typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

export function JevalleneMark({ size = "100%", still = false, className, style }: { size?: number | string; still?: boolean; className?: string; style?: React.CSSProperties }) {
  const animate = !still && !reducedMotion();
  return (
    <svg viewBox="0 0 28 28" width={size} height={size} aria-hidden className={className} style={{ overflow: "visible", ...style }}>
      <circle cx="14" cy="14" r="12.5" fill="none" stroke="currentColor" strokeWidth="1.5" />
      <path d={J} fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
        {animate && <animate attributeName="d" dur="4.8s" repeatCount="indefinite" values={FRAMES} keyTimes={TIMES} calcMode="spline" keySplines={EASE} />}
      </path>
    </svg>
  );
}
