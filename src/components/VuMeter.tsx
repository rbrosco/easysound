import React, { useEffect, useRef, useState } from "react";

interface VuMeterProps {
  peakL: number;
  peakR: number;
  grDb?: number;
  compact?: boolean;
}

function linToMeterPct(lin: number): number {
  if (lin <= 0.0008) return 0;
  const db = 20 * Math.log10(lin);
  return Math.max(0, Math.min(100, ((db + 60) / 60) * 100));
}

export const VuMeter: React.FC<VuMeterProps> = ({ peakL, peakR, grDb = 0, compact = false }) => {
  const pctL = linToMeterPct(peakL);
  const pctR = linToMeterPct(peakR);
  const grPct = Math.min(100, (grDb / 24) * 100);

  const holdRef = useRef({ l: 0, r: 0 });
  const [hold, setHold] = useState({ l: 0, r: 0 });

  useEffect(() => {
    const nextL = pctL >= holdRef.current.l ? pctL : Math.max(0, holdRef.current.l - 1.8);
    const nextR = pctR >= holdRef.current.r ? pctR : Math.max(0, holdRef.current.r - 1.8);
    holdRef.current = { l: nextL, r: nextR };
    setHold({ l: nextL, r: nextR });
  }, [pctL, pctR]);

  const barW = compact ? "w-1.5" : "w-2";

  return (
    <div className="flex gap-[3px] h-full p-[3px] bg-[#04060a] border border-slate-800/90 rounded-lg shadow-inner">
      {[
        { pct: pctL, pk: hold.l, k: "L" },
        { pct: pctR, pk: hold.r, k: "R" },
      ].map(({ pct, pk, k }) => (
        <div
          key={k}
          className={`${barW} h-full relative bg-[#0e1420] rounded-[3px] overflow-hidden`}
        >
          <div
            style={{
              height: `${pct}%`,
              background:
                "linear-gradient(to top, #059669 0%, #4F46E5 55%, #7C3AED 82%, #f43f5e 97%)",
            }}
            className="absolute bottom-0 inset-x-0 rounded-[2px] transition-[height] duration-30"
          />
          {pk > 2 && (
            <div
              style={{ bottom: `${pk}%` }}
              className="absolute inset-x-0 h-[2px] bg-white shadow-[0_0_4px_#fff] transition-[bottom] duration-50"
            />
          )}
        </div>
      ))}
      {!compact && grDb > 0.1 && (
        <div
          className="w-1 h-full relative bg-[#0e1420] rounded-[2px] overflow-hidden"
          title={`Redução do Compressor: -${grDb.toFixed(1)} dB`}
        >
          <div
            style={{ height: `${grPct}%` }}
            className="absolute top-0 inset-x-0 bg-violet-400 transition-[height] duration-50"
          />
        </div>
      )}
    </div>
  );
};
