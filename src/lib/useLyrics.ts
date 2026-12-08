import { useEffect, useState } from "react";
import { ipc } from "./ipc";
import { isSpotify, lineAt, parseLrc, type LyricLine } from "./lyrics";
import { useNow } from "./hooks";
import type { MediaState } from "../types/jevallene";

// One fetch per track for the whole window (several tiles, re-renders): track key -> lines ([] = none found).
const cache = new Map<string, LyricLine[] | Promise<LyricLine[]>>();

function load(media: MediaState): Promise<LyricLine[]> | LyricLine[] {
  const key = `${media.title}\u0000${media.artist}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const pending = ipc
    .lyricsSynced(media.title, media.artist, media.album, Math.round(media.durationMs / 1000))
    .then((lrc) => (lrc ? parseLrc(lrc) : []))
    // Offline / LRCLIB down: no lyrics now, ask again for the next track that plays this one.
    .catch(() => (cache.delete(key), [] as LyricLine[]));
  cache.set(key, pending);
  void pending.then((lines) => cache.has(key) && cache.set(key, lines));
  return pending;
}

/** The lyric line being sung now (Spotify, playing, LRCLIB has timings), else null. Ticks only while it shows. */
export function useLyricLine(media: MediaState, enabled = true): string | null {
  const active = enabled && media.available && !!media.title && isSpotify(media.sourceApp);
  const [lines, setLines] = useState<LyricLine[]>([]);
  useEffect(() => {
    setLines([]);
    if (!active) return;
    let live = true;
    const got = load(media);
    if (Array.isArray(got)) setLines(got);
    else void got.then((l) => live && setLines(l));
    return () => {
      live = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- a new track is a new title / artist
  }, [active, media.title, media.artist]);
  const playing = media.status === "Playing";
  const now = useNow(active && playing && lines.length ? 250 : 0);
  if (!active || !playing || !lines.length) return null;
  const elapsed = media.positionAt > 0 ? Math.max(0, now - media.positionAt) : 0;
  const i = lineAt(lines, media.positionMs + elapsed);
  return i >= 0 && lines[i].text ? lines[i].text : null;
}
