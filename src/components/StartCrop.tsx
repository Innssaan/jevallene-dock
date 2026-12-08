// Crop preview for the Start button picture: the frame has the button's own shape (square tile x width), the
// picture is drawn exactly as the dock will draw it, dragged to move and scrolled / slid to zoom. Kept as a focal
// point + zoom (CSS only), so animated GIF / WebP keep playing and the stored file stays untouched.

import { useRef, useState, type PointerEvent as ReactPointerEvent, type RefObject } from "react";
import { Crosshair } from "lucide-react";
import { Popover } from "./ui";
import { useI18n } from "../i18n";
import { CENTRED, clampZoom, cropStyle, panned } from "../lib/startCrop";
import type { StartCrop } from "../types/jevallene";

const WIDTH = 320;
const MAX_FRAME_H = 150;

export function StartCropDialog(props: {
  anchor: RefObject<HTMLElement | null>;
  src: string;
  /** Button width in square tiles. */
  ratio: number;
  initial: StartCrop | null | undefined;
  onCancel: () => void;
  onApply: (crop: StartCrop) => void;
}) {
  const { t } = useI18n();
  const [crop, setCrop] = useState<StartCrop>(props.initial ?? CENTRED);
  const img = useRef<HTMLImageElement | null>(null);
  const frameH = Math.min(MAX_FRAME_H, (WIDTH - 32) / props.ratio);
  const frameW = frameH * props.ratio;

  const drag = (e: ReactPointerEvent<HTMLDivElement>) => {
    const el = img.current;
    if (!el?.naturalWidth || !el.naturalHeight) return;
    e.preventDefault();
    const target = e.currentTarget;
    target.setPointerCapture(e.pointerId);
    const scale = Math.max(frameW / el.naturalWidth, frameH / el.naturalHeight);
    const [drawnW, drawnH] = [el.naturalWidth * scale, el.naturalHeight * scale];
    let [px, py] = [e.clientX, e.clientY];
    const move = (ev: PointerEvent) => {
      const [dx, dy] = [ev.clientX - px, ev.clientY - py];
      [px, py] = [ev.clientX, ev.clientY];
      setCrop((c) => ({ ...c, x: panned(c.x, dx, drawnW, frameW, c.zoom), y: panned(c.y, dy, drawnH, frameH, c.zoom) }));
    };
    const up = () => {
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", up);
      target.removeEventListener("pointercancel", up);
    };
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", up);
    target.addEventListener("pointercancel", up);
  };

  const zoomTo = (zoom: number) => setCrop((c) => ({ ...c, zoom: clampZoom(zoom) }));

  return (
    <Popover anchor={props.anchor} open onClose={props.onCancel} width={WIDTH} testId="start-crop">
      <div className="flex flex-col gap-3 p-1" data-no-drag>
        <div className="text-[13px] font-semibold">{t("startbtn.crop")}</div>
        <div
          data-testid="start-crop-frame"
          className="relative mx-auto cursor-grab touch-none overflow-hidden active:cursor-grabbing"
          style={{ width: frameW, height: frameH, borderRadius: frameH * 0.22, background: "rgba(0,0,0,0.35)", boxShadow: "0 0 0 1px rgba(255,255,255,0.18)" }}
          onPointerDown={drag}
          onWheel={(e) => zoomTo(crop.zoom * Math.exp(-e.deltaY * 0.0015))}
        >
          <img ref={img} src={props.src} alt="" draggable={false} className="pointer-events-none absolute inset-0 h-full w-full select-none" style={cropStyle(crop)} />
        </div>
        <div className="text-center text-[11px] opacity-60">{t("startbtn.cropHint")}</div>
        <label className="flex items-center gap-2 text-[12px]">
          <span className="w-12 shrink-0 opacity-75">{t("startbtn.zoom")}</span>
          <input
            type="range"
            min={1}
            max={5}
            step={0.01}
            value={crop.zoom}
            onChange={(e) => zoomTo(Number(e.target.value))}
            className="min-w-0 flex-1"
            aria-label={t("startbtn.zoom")}
          />
          <button type="button" className="lb-focus rounded-md p-1 opacity-75 hover:opacity-100" title={t("common.reset")} aria-label={t("common.reset")} onClick={() => setCrop(CENTRED)}>
            <Crosshair size={14} strokeWidth={1.75} />
          </button>
        </label>
        <div className="flex justify-end gap-2">
          <button type="button" className="lb-focus rounded-lg px-3 py-1.5 text-[12px] opacity-80 hover:opacity-100" onClick={props.onCancel}>
            {t("common.close")}
          </button>
          <button
            type="button"
            data-testid="start-crop-apply"
            className="lb-focus rounded-lg px-3 py-1.5 text-[12px] font-semibold"
            style={{ background: "var(--lb-accent)", color: "#fff" }}
            onClick={() => props.onApply(crop)}
          >
            {t("common.save")}
          </button>
        </div>
      </div>
    </Popover>
  );
}
