// Rupiah exchange rates: "USD Rp16.450" for the currencies picked in Settings › Widgets.
// open.er-api.com (free, no key, refreshed daily); its terms ask for the source to be credited.

import { Coins } from "lucide-react";
import { useEffect, useState } from "react";
import { WidgetCard } from "../components/ui";
import { useI18n } from "../i18n";
import { formatMoney } from "../lib/format";
import { errorMessage, ipc } from "../lib/ipc";
import { usePreview, useSettings } from "../lib/hooks";
import type { RupiahRates, WidgetProps } from "../types/jevallene";

const SAMPLE: RupiahRates = { rates: [{ code: "USD", idr: 16450 }, { code: "SGD", idr: 12300 }, { code: "SAR", idr: 4380 }], updated: null };

export function RupiahWidget({ span }: WidgetProps) {
  const { t } = useI18n();
  const preview = usePreview();
  const codes = (useSettings()?.providers.ratesCurrencies ?? []).join(",");
  const [data, setData] = useState<RupiahRates | null>(preview ? SAMPLE : null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (preview) return;
    let alive = true;
    const load = () =>
      ipc
        .rupiahRates()
        .then((d) => alive && (setData(d), setError(null)))
        .catch((e) => alive && setError(errorMessage(e)));
    void load();
    // The source updates once a day: hourly is plenty.
    const id = window.setInterval(load, 60 * 60_000);
    return () => {
      alive = false;
      window.clearInterval(id);
    };
  }, [preview, codes]);

  const shown = (data?.rates ?? []).slice(0, span === "1x1" ? 1 : span === "2x1" ? 2 : 3);
  const all = (data?.rates ?? []).map((r) => `1 ${r.code} = ${formatMoney(r.idr, "IDR")}`).join("\n");
  const title = error ?? `${t("rupiah.title")}\n${all}\n${t("rupiah.source")}`;

  return (
    <WidgetCard span={span} title={title} className="justify-around gap-2">
      {!shown.length ? (
        <span className="flex items-center gap-1.5 lb-muted">
          <Coins size={15} /> {error ? "!" : "…"}
        </span>
      ) : (
        shown.map((r) => (
          <div key={r.code} className="min-w-0 leading-tight">
            <div className="lb-muted font-semibold" style={{ fontSize: "var(--lb-small)" }}>{r.code}</div>
            <div className="truncate font-semibold tabular-nums">{formatMoney(r.idr, "IDR")}</div>
          </div>
        ))
      )}
    </WidgetCard>
  );
}
