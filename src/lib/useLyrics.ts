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

export type LyricsNow = {
  /** The track has timed lyrics (Spotify, LRCLIB found them): stays true between lines and while paused. */
  has: boolean;
  /** The line being sung now, null before the first line, in a gap, or while paused. */
  line: string | null;
  /** The next non-empty line, for a dimmed preview. */
  next: string | null;
  /** The last non-empty line before the current one, dimmed above it in the full lyrics view. */
  prev: string | null;
  /** Every timed line (karaoke list) and the one under way (-1 before the first). */
  lines: LyricLine[];
  index: number;
};

/** Lyrics for the playing Spotify track, following its position. Ticks (250 ms) only while it plays with lyrics. */
export function useLyrics(media: MediaState, enabled = true): LyricsNow {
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
  const has = active && lines.length > 0;
  const now = useNow(has && playing ? 250 : 0);
  if (!has) return { has: false, line: null, next: null, prev: null, lines: [], index: -1 };
  const elapsed = playing && media.positionAt > 0 ? Math.max(0, now - media.positionAt) : 0;
  const i = lineAt(lines, media.positionMs + elapsed);
  const next = lines.slice(i + 1).find((l) => l.text)?.text ?? null;
  const prev = lines.slice(0, Math.max(0, i)).reverse().find((l) => l.text)?.text ?? null;
  return { has, line: playing && i >= 0 && lines[i].text ? lines[i].text : null, next, prev, lines, index: i };
}

/** The lyric line being sung now (Spotify, playing, LRCLIB has timings), else null. */
export function useLyricLine(media: MediaState, enabled = true): string | null {
  return useLyrics(media, enabled).line;
}
