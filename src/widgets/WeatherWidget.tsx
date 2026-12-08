// Weather (Open-Meteo, no key): sky-gradient tile with condition, city and temperature; the flyout
// has the hourly strip, the 7-day forecast and an inline city search (Open-Meteo geocoding).

import {
  Cloud,
  CloudDrizzle,
  CloudFog,
  CloudLightning,
  CloudRain,
  CloudSnow,
  CloudSun,
  MapPin,
  Moon,
  Search,
  Sun,
  X,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Popover, ProviderState, WidgetCard } from "../components/ui";
import { useI18n, type TranslationKey } from "../i18n";
import { formatHour, formatWeekdayShort } from "../lib/format";
import { errorMessage, ipc } from "../lib/ipc";
import { patchSettings, usePreview, useProvider } from "../lib/hooks";
import type { GeoPlace, Region, WeatherData, WidgetProps } from "../types/jevallene";

export function weatherIcon(code: number | null, isDay = true): LucideIcon {
  if (code === null) return Cloud;
  if (code === 0) return isDay ? Sun : Moon;
  if (code <= 2) return CloudSun;
  if (code === 3) return Cloud;
  if (code === 45 || code === 48) return CloudFog;
  if (code >= 51 && code <= 57) return CloudDrizzle;
  if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return CloudRain;
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return CloudSnow;
  if (code >= 95) return CloudLightning;
  return Cloud;
}

/** WMO weather code -> short condition label. */
function conditionKey(code: number | null): TranslationKey {
  if (code === null) return "weather.cond.unknown";
  if (code === 0) return "weather.cond.clear";
  if (code === 1) return "weather.cond.mainlyClear";
  if (code === 2) return "weather.cond.partlyCloudy";
  if (code === 3) return "weather.cond.overcast";
  if (code === 45 || code === 48) return "weather.cond.fog";
  if (code >= 51 && code <= 57) return "weather.cond.drizzle";
  if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return "weather.cond.rain";
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return "weather.cond.snow";
  if (code >= 95) return "weather.cond.thunder";
  return "weather.cond.unknown";
}

/** Sun-tinted when the sky is clear-ish by day, soft white otherwise. */
function WeatherGlyph({ code, isDay = true, size }: { code: number | null; isDay?: boolean; size: number }) {
  const Icon = weatherIcon(code, isDay);
  const sunny = isDay && code !== null && code <= 2;
  return <Icon size={size} strokeWidth={2.2} className="shrink-0" style={{ color: sunny ? "oklch(86% 0.15 85)" : "rgb(255 255 255 / 0.92)", filter: "drop-shadow(0 1px 2px rgb(0 0 0 / 0.25))" }} />;
}

export type Sky = "hot" | "sun" | "night" | "cloud" | "fog" | "rain" | "storm" | "snow";

/** Which animated sky a reading gets; "hot" is a clear day at 32 °C (90 °F) or more. */
export function skyOf(d: Pick<WeatherData, "code" | "isDay" | "current" | "unit">): Sky {
  const c = d.code;
  if (c === null) return d.isDay ? "cloud" : "night";
  if (c >= 95) return "storm";
  if ((c >= 51 && c <= 67) || (c >= 80 && c <= 82)) return "rain";
  if ((c >= 71 && c <= 77) || c === 85 || c === 86) return "snow";
  if (c === 45 || c === 48) return "fog";
  if (c >= 2) return d.isDay ? "cloud" : "night";
  if (!d.isDay) return "night";
  const celsius = d.current === null ? null : d.unit === "F" ? ((d.current - 32) * 5) / 9 : d.current;
  return celsius !== null && celsius >= 32 ? "hot" : "sun";
}

const SKY_BG: Record<Sky, string> = {
  hot: "linear-gradient(135deg in oklch, #E0661F 0%, #F5B13D 100%)",
  sun: "linear-gradient(135deg in oklch, #2575D6 0%, #4EA4F5 100%)",
  night: "linear-gradient(135deg in oklch, #1B2450 0%, #3A3F86 100%)",
  cloud: "linear-gradient(135deg in oklch, #4A6A92 0%, #7D97B8 100%)",
  fog: "linear-gradient(135deg in oklch, #67768A 0%, #97A3B3 100%)",
  rain: "linear-gradient(135deg in oklch, #2D4A6E 0%, #4F6F96 100%)",
  storm: "linear-gradient(135deg in oklch, #1D2236 0%, #3B3F5E 100%)",
  snow: "linear-gradient(135deg in oklch, #5C7FA8 0%, #A8C1DD 100%)",
};

/** Animated sky behind the tile / flyout header. Pure CSS (index.css, .lb-wx-*), ~20 fps, off in eco and reduced motion. */
export function WeatherSky({ sky }: { sky: Sky }) {
  const layers: Record<Sky, string[]> = {
    hot: ["sun", "heat"],
    sun: ["sun"],
    night: ["stars"],
    cloud: ["clouds"],
    fog: ["fog"],
    rain: ["clouds", "rain"],
    storm: ["clouds", "rain", "flash"],
    snow: ["snow"],
  };
  return (
    <div aria-hidden className="lb-wx" data-sky={sky} style={{ background: SKY_BG[sky] }}>
      {layers[sky].map((l) => (
        <div key={l} className={`lb-wx-${l}`} />
      ))}
    </div>
  );
}

const deg = (v: number | null | undefined) => (v === null || v === undefined ? "–" : `${Math.round(v)}°`);

export function CitySearch({ onDone }: { onDone: () => void }) {
  const { t, lang } = useI18n();
  const [query, setQuery] = useState("");
  const [places, setPlaces] = useState<GeoPlace[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const q = query.trim();
    setError(null);
    if (q.length < 2) return setPlaces([]);
    let alive = true;
    const timer = window.setTimeout(() => {
      ipc
        .geocodeCity(q, lang)
        .then((p) => alive && setPlaces(p))
        .catch((err) => alive && setError(errorMessage(err)));
    }, 300);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [query, lang]);

  const [bmkg, setBmkg] = useState(false);
  const pick = (p: GeoPlace) => {
    // A city picked here means Open-Meteo again: the BMKG village is dropped.
    void patchSettings((s) => ({ ...s, providers: { ...s.providers, weatherCity: p.name, weatherLatitude: p.latitude, weatherLongitude: p.longitude, weatherBmkgCode: "" } }));
    onDone();
  };

  if (bmkg) return <BmkgPicker onDone={onDone} onBack={() => setBmkg(false)} />;

  return (
    <div className="flex flex-col gap-1.5">
      <label className="flex items-center gap-2 rounded-full px-3 py-1.5" style={{ background: "var(--lb-card)" }}>
        <Search size={13} strokeWidth={2.4} className="shrink-0 lb-muted" />
        <input
          autoFocus
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t("weather.searchCity")}
          aria-label={t("weather.searchCity")}
          className="min-w-0 flex-1 border-none bg-transparent text-[12.5px] outline-none"
          style={{ color: "var(--lb-text)" }}
        />
      </label>
      {error && <div className="px-1 text-[11.5px]" style={{ color: "var(--lb-amber)" }}>{error}</div>}
      {places.map((p) => (
        <button key={`${p.latitude},${p.longitude}`} className="lb-row lb-focus flex items-center gap-2 rounded-lg border-none bg-transparent px-2 py-1.5 text-start" onClick={() => pick(p)}>
          <MapPin size={13} strokeWidth={2.4} className="shrink-0 lb-muted" />
          <span className="min-w-0 flex-1">
            <span className="block truncate text-[12.5px] font-semibold">{p.name}</span>
            <span className="block truncate text-[11px] lb-muted">{[p.admin, p.country].filter(Boolean).join(", ")}</span>
          </span>
        </button>
      ))}
      <button className="lb-row lb-focus flex items-center gap-2 rounded-lg border-none bg-transparent px-2 py-1.5 text-start text-[12px] font-semibold" style={{ color: "var(--lb-accent)" }} onClick={() => setBmkg(true)}>
        <MapPin size={13} strokeWidth={2.4} className="shrink-0" /> {t("weather.bmkg")}
      </button>
    </div>
  );
}

const BMKG_LEVELS: TranslationKey[] = ["weather.province", "weather.regency", "weather.district", "weather.village"];

/** Province › regency › district › village (Kemendagri codes); the village's code drives the BMKG forecast. */
function BmkgPicker({ onDone, onBack }: { onDone: () => void; onBack: () => void }) {
  const { t } = useI18n();
  const [trail, setTrail] = useState<Region[]>([]);
  const [items, setItems] = useState<Region[] | null>(null);
  const [filter, setFilter] = useState("");
  const [error, setError] = useState<string | null>(null);
  const parent = trail.at(-1)?.code ?? "";

  useEffect(() => {
    let alive = true;
    setItems(null);
    setFilter("");
    setError(null);
    ipc
      .weatherRegions(parent)
      .then((r) => alive && setItems(r))
      .catch((err) => alive && setError(errorMessage(err)));
    return () => {
      alive = false;
    };
  }, [parent]);

  const choose = (r: Region) => {
    if (trail.length < 3) return setTrail([...trail, r]);
    const regency = trail[1].name.replace(/^(Kabupaten|Kota)( Administrasi)? /, "");
    void patchSettings((s) => ({ ...s, providers: { ...s.providers, weatherBmkgCode: r.code, weatherCity: `${r.name}, ${regency}` } }));
    onDone();
  };

  const q = filter.trim().toLowerCase();
  const shown = (items ?? []).filter((r) => !q || r.name.toLowerCase().includes(q));
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-1.5">
        <button className="lb-icon-btn lb-focus h-7 shrink-0 px-2 text-[11.5px] font-semibold" style={{ background: "var(--lb-card)" }} onClick={() => (trail.length ? setTrail(trail.slice(0, -1)) : onBack())}>
          {t("setup.back")}
        </button>
        <div className="min-w-0 flex-1 truncate text-[11.5px] lb-muted">{trail.length ? trail.map((r) => r.name).join(" › ") : t("weather.bmkg")}</div>
      </div>
      <label className="flex items-center gap-2 rounded-full px-3 py-1.5" style={{ background: "var(--lb-card)" }}>
        <Search size={13} strokeWidth={2.4} className="shrink-0 lb-muted" />
        <input
          autoFocus
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          placeholder={t(BMKG_LEVELS[trail.length])}
          aria-label={t(BMKG_LEVELS[trail.length])}
          className="min-w-0 flex-1 border-none bg-transparent text-[12.5px] outline-none"
          style={{ color: "var(--lb-text)" }}
        />
      </label>
      {error && <div className="px-1 text-[11.5px]" style={{ color: "var(--lb-amber)" }}>{error}</div>}
      {!items && !error && <div className="px-2 py-1 text-[11.5px] lb-muted">{t("common.loading")}</div>}
      <div className="flex max-h-[240px] flex-col overflow-y-auto">
        {shown.map((r) => (
          <button key={r.code} className="lb-row lb-focus rounded-lg border-none bg-transparent px-2 py-1.5 text-start text-[12.5px]" onClick={() => choose(r)}>
            {r.name}
          </button>
        ))}
      </div>
    </div>
  );
}

function Forecast({ d }: { d: WeatherData }) {
  const { t } = useI18n();
  const hours = d.hourly.slice(0, 6);
  const days = d.daily ?? [];
  return (
    <>
      <div className="relative flex items-center gap-3 overflow-hidden rounded-xl px-3 py-3 text-white" style={{ textShadow: "0 1px 2px rgb(0 0 0 / 0.3)" }}>
        <WeatherSky sky={skyOf(d)} />
        <span className="relative"><WeatherGlyph code={d.code} isDay={d.isDay} size={40} /></span>
        <div className="relative text-[34px] font-light leading-none tabular-nums">{deg(d.current)}</div>
        <div className="relative min-w-0 flex-1 text-[12.5px] leading-snug" style={{ color: "rgb(255 255 255 / 0.88)" }}>
          {t(conditionKey(d.code))} · {t("weather.highLow", { high: deg(d.high), low: deg(d.low) })}
        </div>
      </div>
      <div className="grid grid-cols-6 gap-1 rounded-lg px-1.5 py-2" style={{ background: "var(--lb-card)" }}>
        {hours.map((h, i) => (
          <div key={h.time} className="flex min-w-0 flex-col items-center gap-1 text-[11px]">
            <span className="whitespace-nowrap lb-muted" style={{ fontWeight: i === 0 ? 650 : 450 }}>{i === 0 ? t("weather.now") : formatHour(new Date(h.time))}</span>
            <WeatherGlyph code={h.code} size={16} />
            <span className="font-semibold tabular-nums">{deg(h.temp)}</span>
          </div>
        ))}
      </div>
      {days.length > 0 && (
        <div className="flex flex-col">
          {days.map((day, i) => (
            <div key={day.date} className="flex items-center gap-3 px-2 py-[5px] text-[12.5px]">
              <span className="w-[72px] shrink-0 truncate font-medium capitalize">{i === 0 ? t("common.today") : formatWeekdayShort(new Date(`${day.date}T12:00`))}</span>
              <WeatherGlyph code={day.code} size={16} />
              <span className="flex-1" />
              <span className="w-[34px] text-end tabular-nums lb-muted">{deg(day.low)}</span>
              <span className="w-[34px] text-end font-semibold tabular-nums">{deg(day.high)}</span>
            </div>
          ))}
        </div>
      )}
      {d.source && <div className="px-2 text-[10.5px] lb-muted">{t("weather.source", { name: d.source })}</div>}
    </>
  );
}

export function WeatherWidget({ span }: WidgetProps) {
  const { t } = useI18n();
  const view = useProvider<WeatherData>("weather");
  const preview = usePreview();
  const [open, setOpen] = useState(false);
  const [searching, setSearching] = useState(false);
  const ref = useRef<HTMLDivElement | null>(null);

  if (!view.data) {
    return <ProviderState span={span} providerId="weather" glyph={<CloudSun size={20} />} name={t("weather.name")} status={view.status} error={view.error} tab="widgets" />;
  }
  const d = view.data;

  return (
    <>
      <WidgetCard
        span={span}
        cardRef={ref}
        className="gap-2 text-white [text-shadow:0_1px_2px_rgb(0_0_0/0.35)]"
        title={view.error ?? t("weather.title", { city: d.city, high: d.high ?? "–", low: d.low ?? "–" })}
        onClick={() => !preview && setOpen((o) => !o)}
      >
        <WeatherSky sky={skyOf(d)} />
        {span === "1x1" ? (
          <div className="relative flex w-full items-center justify-center gap-1.5">
            <WeatherGlyph code={d.code} isDay={d.isDay} size={20} />
            <span className="font-light tabular-nums" style={{ fontSize: "var(--lb-large)" }}>{deg(d.current)}</span>
          </div>
        ) : (
          <>
            <div className="relative min-w-0 flex-1 leading-tight">
              <div className="truncate font-semibold">{t(conditionKey(d.code))}</div>
              <div className="truncate" style={{ fontSize: "var(--lb-small)", color: "rgb(255 255 255 / 0.78)" }}>{d.city}</div>
            </div>
            <span className="relative font-light tabular-nums" style={{ fontSize: "calc(var(--lb-large) + 4px)" }}>{deg(d.current)}</span>
            <span className="relative">
              <WeatherGlyph code={d.code} isDay={d.isDay} size={span === "3x1" ? 26 : 22} />
            </span>
          </>
        )}
      </WidgetCard>
      <Popover anchor={ref} open={open} onClose={() => setOpen(false)} width={340} testId="weather-popover">
        <div className="flex flex-col gap-2.5">
          <div className="flex items-center gap-2">
            <div className="min-w-0 flex-1 truncate text-[14px] font-bold">{d.city}</div>
            <button className="lb-focus shrink-0 rounded-full border-none px-2.5 py-1 text-[11.5px] font-semibold" style={{ background: "var(--lb-card)", color: "var(--lb-accent)" }} onClick={() => setSearching((s) => !s)}>
              {searching ? t("common.done") : t("weather.change")}
            </button>
            <button className="lb-icon-btn h-7 w-7 shrink-0" aria-label={t("common.close")} onClick={() => setOpen(false)}>
              <X size={15} strokeWidth={2.4} />
            </button>
          </div>
          {searching ? <CitySearch onDone={() => setSearching(false)} /> : <Forecast d={d} />}
        </div>
      </Popover>
    </>
  );
}
