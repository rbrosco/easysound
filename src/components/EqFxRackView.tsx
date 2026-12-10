import React from "react";
import { Activity, AudioWaveform, Sliders, Sparkles } from "lucide-react";
import {
  EQ_FREQUENCIES,
  EQ_PRESETS,
  type BusState,
  type FxState,
  type StripState,
} from "../types/mixer";
import { StudioSelect } from "./StudioSelect";

interface EqFxRackViewProps {
  buses: BusState[];
  strips: StripState[];
  selectedBusId: number;
  fx: FxState;
  duckerGrDb: number;
  onSelectBus: (id: number) => void;
  onBusChange: (bus: BusState) => void;
  onStripChange: (strip: StripState) => void;
  onFxChange: (fx: FxState) => void;
}

export const EqFxRackView: React.FC<EqFxRackViewProps> = ({
  buses,
  strips,
  selectedBusId,
  fx,
  duckerGrDb,
  onSelectBus,
  onBusChange,
  onStripChange,
  onFxChange,
}) => {
  const bus = buses[selectedBusId] ?? buses[0];

  const updateBand = (idx: number, val: number) => {
    const eq_bands = [...bus.eq_bands];
    eq_bands[idx] = val;
    onBusChange({ ...bus, eq_bands });
  };

  const applyEqPreset = (values: number[]) => {
    onBusChange({ ...bus, eq_enabled: true, eq_bands: [...values] });
  };

  const svgW = 760;
  const svgH = 112;
  const pts = bus.eq_bands.map((g, idx) => {
    const x = 22 + (idx / 14) * (svgW - 44);
    const y = svgH / 2 - (g / 12) * (svgH / 2 - 12);
    return [x, y] as const;
  });
  const pathD = pts.map(([x, y], idx) => (idx === 0 ? `M ${x} ${y}` : `L ${x} ${y}`)).join(" ");
  const fillD = `${pathD} L ${pts[pts.length - 1][0]} ${svgH / 2} L ${pts[0][0]} ${svgH / 2} Z`;

  const triggerOptions = strips.map((s) => ({
    value: String(s.id),
    label: s.is_virtual ? s.name : `IN ${s.id + 1}: ${s.name}`,
  }));

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-4 flex flex-col gap-4">
      {/* 15-Band Graphic Equalizer Card */}
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg ring-1 ring-white/[0.04]">
        <div className="flex items-center justify-between border-b border-slate-800/80 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-violet-500/15 border border-violet-500/35 flex items-center justify-center text-violet-300">
              <Sliders size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">
                Equalizador Gráfico ISO 15 Bandas — {bus.label} ({bus.name})
              </h2>
              <p className="text-[11px] text-slate-400">
                Duplo clique em qualquer barra para zerar a frequência
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onBusChange({ ...bus, eq_enabled: !bus.eq_enabled })}
              className={`h-8 px-3 rounded-lg text-xs font-bold border transition-all ${
                bus.eq_enabled
                  ? "bg-cyan-500/20 border-cyan-400 text-cyan-200"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              EQ: {bus.eq_enabled ? "ATIVO" : "DESLIGADO"}
            </button>
            <button
              type="button"
              onClick={() => onBusChange({ ...bus, limiter_enabled: !bus.limiter_enabled })}
              className={`h-8 px-3 rounded-lg text-xs font-bold border transition-all ${
                bus.limiter_enabled
                  ? "bg-violet-500/20 border-violet-400 text-violet-200"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              LIMITER: {bus.limiter_enabled ? "ON" : "OFF"}
            </button>
          </div>
        </div>

        {/* Bus Selector + EQ Presets */}
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1.5">
            {buses.map((b) => (
              <button
                key={b.id}
                type="button"
                onClick={() => onSelectBus(b.id)}
                className={`h-7 px-2.5 rounded-lg font-mono text-[11px] font-bold border transition-all ${
                  b.id === bus.id
                    ? b.is_virtual
                      ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                      : "bg-violet-500/25 border-violet-400 text-violet-100"
                    : "bg-slate-900 border-slate-800 text-slate-400 hover:text-slate-200"
                }`}
              >
                {b.label} {b.eq_enabled ? "•" : ""}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap gap-1.5">
            {Object.entries(EQ_PRESETS).map(([name, vals]) => (
              <button
                key={name}
                type="button"
                onClick={() => applyEqPreset(vals)}
                className="h-7 px-2.5 rounded-lg bg-slate-800/80 hover:bg-slate-700 border border-slate-700 text-[11px] font-semibold text-slate-200 transition-colors"
              >
                {name}
              </button>
            ))}
          </div>
        </div>

        {/* SVG Frequency Curve */}
        <div className="rounded-xl bg-[#080c14] border border-slate-800 p-2 shadow-inner">
          <svg viewBox={`0 0 ${svgW} ${svgH}`} className="w-full h-[112px] block">
            <line x1={0} y1={svgH / 2} x2={svgW} y2={svgH / 2} stroke="rgba(255,255,255,0.14)" strokeDasharray="4 4" />
            <line x1={0} y1={18} x2={svgW} y2={18} stroke="rgba(255,255,255,0.05)" />
            <line x1={0} y1={svgH - 18} x2={svgW} y2={svgH - 18} stroke="rgba(255,255,255,0.05)" />
            <path
              d={fillD}
              fill={
                bus.eq_enabled
                  ? bus.is_virtual
                    ? "rgba(34,211,238,0.18)"
                    : "rgba(245,158,11,0.18)"
                  : "rgba(148,163,184,0.07)"
              }
            />
            <path
              d={pathD}
              fill="none"
              stroke={bus.eq_enabled ? (bus.is_virtual ? "#06B6D4" : "#7C3AED") : "#64748b"}
              strokeWidth={2.4}
            />
            {pts.map(([x, y], i) => (
              <circle
                key={i}
                cx={x}
                cy={y}
                r={3.8}
                fill={bus.eq_enabled ? (bus.is_virtual ? "#06B6D4" : "#7C3AED") : "#64748b"}
              />
            ))}
          </svg>
        </div>

        {/* 15 Vertical ISO Sliders */}
        <div className="grid grid-cols-15 gap-1.5 rounded-xl bg-[#080c14] border border-slate-800 p-3 shadow-inner">
          {EQ_FREQUENCIES.map((freq, idx) => (
            <div key={freq} className="flex flex-col items-center gap-1.5">
              <span
                className={`font-mono text-[9.5px] tabular-nums ${
                  Math.abs(bus.eq_bands[idx]) > 0.1 ? "text-violet-300 font-bold" : "text-slate-500"
                }`}
              >
                {bus.eq_bands[idx] > 0 ? "+" : ""}
                {bus.eq_bands[idx].toFixed(1)}
              </span>
              <input
                type="range"
                className="eq-vertical-slider"
                min={-12}
                max={12}
                step={0.5}
                value={bus.eq_bands[idx]}
                onChange={(e) => updateBand(idx, Number(e.target.value))}
                onDoubleClick={() => updateBand(idx, 0)}
                title={`${freq} Hz`}
              />
              <span className="font-mono text-[9px] font-bold text-slate-400">{freq}</span>
            </div>
          ))}
        </div>
      </div>

      {/* Studio FX Rack: Reverb / Delay / Sidechain Auto-Ducker */}
      <div className="grid grid-cols-3 gap-4">
        {/* Reverb */}
        <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
          <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
            <span className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-slate-100">
              <Sparkles size={15} className="text-violet-400" /> Studio Reverb
            </span>
            <button
              type="button"
              onClick={() => onFxChange({ ...fx, reverb: { ...fx.reverb, enabled: !fx.reverb.enabled } })}
              className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border ${
                fx.reverb.enabled
                  ? "bg-violet-500/20 border-violet-400 text-violet-200"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              {fx.reverb.enabled ? "ATIVO" : "OFF"}
            </button>
          </div>
          {[
            { lbl: "Tamanho da Sala", val: `${Math.round(fx.reverb.room_size * 100)}%`, min: 0.1, max: 0.98, step: 0.01, cur: fx.reverb.room_size, set: (v: number) => onFxChange({ ...fx, reverb: { ...fx.reverb, room_size: v } }) },
            { lbl: "Amortecimento HF", val: `${Math.round(fx.reverb.damping * 100)}%`, min: 0, max: 1, step: 0.01, cur: fx.reverb.damping, set: (v: number) => onFxChange({ ...fx, reverb: { ...fx.reverb, damping: v } }) },
            { lbl: "Pre-Delay", val: `${Math.round(fx.reverb.pre_delay_ms)} ms`, min: 0, max: 120, step: 1, cur: fx.reverb.pre_delay_ms, set: (v: number) => onFxChange({ ...fx, reverb: { ...fx.reverb, pre_delay_ms: v } }) },
            { lbl: "Abertura Estéreo", val: `${Math.round(fx.reverb.width * 100)}%`, min: 0, max: 1, step: 0.02, cur: fx.reverb.width, set: (v: number) => onFxChange({ ...fx, reverb: { ...fx.reverb, width: v } }) },
            { lbl: "Retorno Wet", val: `${fx.reverb.wet_db.toFixed(1)} dB`, min: -30, max: 6, step: 0.5, cur: fx.reverb.wet_db, set: (v: number) => onFxChange({ ...fx, reverb: { ...fx.reverb, wet_db: v } }) },
          ].map((p) => (
            <div key={p.lbl} className="flex flex-col gap-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">{p.lbl}</span>
                <span className="font-mono text-violet-300">{p.val}</span>
              </div>
              <input type="range" className="studio-range w-full" min={p.min} max={p.max} step={p.step} value={p.cur} onChange={(e) => p.set(Number(e.target.value))} />
            </div>
          ))}
        </div>

        {/* Delay */}
        <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
          <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
            <span className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-slate-100">
              <AudioWaveform size={15} className="text-cyan-400" /> Stereo Delay
            </span>
            <button
              type="button"
              onClick={() => onFxChange({ ...fx, delay: { ...fx.delay, enabled: !fx.delay.enabled } })}
              className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border ${
                fx.delay.enabled
                  ? "bg-cyan-500/20 border-cyan-400 text-cyan-200"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              {fx.delay.enabled ? "ATIVO" : "OFF"}
            </button>
          </div>
          {[
            { lbl: "Tempo (ms)", val: `${Math.round(fx.delay.time_ms)} ms`, min: 20, max: 1200, step: 5, cur: fx.delay.time_ms, set: (v: number) => onFxChange({ ...fx, delay: { ...fx.delay, time_ms: v } }) },
            { lbl: "Feedback", val: `${Math.round(fx.delay.feedback * 100)}%`, min: 0, max: 0.88, step: 0.01, cur: fx.delay.feedback, set: (v: number) => onFxChange({ ...fx, delay: { ...fx.delay, feedback: v } }) },
            { lbl: "Corte de Agudos", val: `${Math.round(fx.delay.high_cut_hz)} Hz`, min: 800, max: 16000, step: 100, cur: fx.delay.high_cut_hz, set: (v: number) => onFxChange({ ...fx, delay: { ...fx.delay, high_cut_hz: v } }) },
            { lbl: "Retorno Wet", val: `${fx.delay.wet_db.toFixed(1)} dB`, min: -30, max: 6, step: 0.5, cur: fx.delay.wet_db, set: (v: number) => onFxChange({ ...fx, delay: { ...fx.delay, wet_db: v } }) },
          ].map((p) => (
            <div key={p.lbl} className="flex flex-col gap-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">{p.lbl}</span>
                <span className="font-mono text-cyan-300">{p.val}</span>
              </div>
              <input type="range" className="studio-range cyan w-full" min={p.min} max={p.max} step={p.step} value={p.cur} onChange={(e) => p.set(Number(e.target.value))} />
            </div>
          ))}
          <button
            type="button"
            onClick={() => onFxChange({ ...fx, delay: { ...fx.delay, ping_pong: !fx.delay.ping_pong } })}
            className={`mt-auto h-8 rounded-xl text-xs font-bold border transition-all ${
              fx.delay.ping_pong
                ? "bg-cyan-500/20 border-cyan-400 text-cyan-200"
                : "bg-slate-900 border-slate-700 text-slate-400"
            }`}
          >
            Ping-Pong Estéreo: {fx.delay.ping_pong ? "ATIVADO" : "DUAL MONO"}
          </button>
        </div>

        {/* Auto-Ducker */}
        <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
          <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
            <span className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-slate-100">
              <Activity size={15} className="text-indigo-400" /> Auto-Ducker
            </span>
            <button
              type="button"
              onClick={() => onFxChange({ ...fx, ducker: { ...fx.ducker, enabled: !fx.ducker.enabled } })}
              className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border ${
                fx.ducker.enabled
                  ? "bg-indigo-500/20 border-violet-400 text-indigo-200"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              {fx.ducker.enabled ? "ATIVO" : "OFF"}
            </button>
          </div>

          <div className="flex items-center justify-between gap-2">
            <span className="text-[11px] font-medium text-slate-300">Gatilho (Voz):</span>
            <StudioSelect
              value={String(fx.ducker.trigger_strip)}
              options={triggerOptions}
              accent="amber"
              size="sm"
              className="w-44"
              onChange={(v) => onFxChange({ ...fx, ducker: { ...fx.ducker, trigger_strip: Number(v) } })}
            />
          </div>

          {[
            { lbl: "Limiar (Threshold)", val: `${fx.ducker.threshold_db.toFixed(0)} dBFS`, min: -50, max: -5, step: 1, cur: fx.ducker.threshold_db, set: (v: number) => onFxChange({ ...fx, ducker: { ...fx.ducker, threshold_db: v } }) },
            { lbl: "Atenuação (Depth)", val: `${fx.ducker.duck_depth_db.toFixed(0)} dB`, min: -36, max: 0, step: 1, cur: fx.ducker.duck_depth_db, set: (v: number) => onFxChange({ ...fx, ducker: { ...fx.ducker, duck_depth_db: v } }) },
            { lbl: "Retorno (Release)", val: `${Math.round(fx.ducker.release_ms)} ms`, min: 60, max: 1600, step: 20, cur: fx.ducker.release_ms, set: (v: number) => onFxChange({ ...fx, ducker: { ...fx.ducker, release_ms: v } }) },
          ].map((p) => (
            <div key={p.lbl} className="flex flex-col gap-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">{p.lbl}</span>
                <span className="font-mono text-violet-300">{p.val}</span>
              </div>
              <input type="range" className="studio-range w-full" min={p.min} max={p.max} step={p.step} value={p.cur} onChange={(e) => p.set(Number(e.target.value))} />
            </div>
          ))}

          <div className="flex items-center justify-between text-[11px] pt-1 border-t border-slate-800/80">
            <span className="text-slate-400">Redução ao vivo:</span>
            <span className="font-mono font-bold text-violet-300">-{duckerGrDb.toFixed(1)} dB</span>
          </div>

          <div className="flex flex-wrap gap-1.5">
            {strips.slice(5).map((s) => (
              <button
                key={s.id}
                type="button"
                onClick={() => onStripChange({ ...s, duck_enable: !s.duck_enable })}
                className={`h-7 px-2.5 rounded-lg text-[10.5px] font-semibold border transition-all ${
                  s.duck_enable
                    ? "bg-violet-500/20 border-violet-400 text-violet-200"
                    : "bg-slate-900 border-slate-700 text-slate-400"
                }`}
              >
                Abaixar {s.name}
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};
