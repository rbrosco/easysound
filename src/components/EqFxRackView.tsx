import React from "react";
import { Activity, AudioWaveform, Disc3, Globe, Sliders, Sparkles, Waves } from "lucide-react";
import {
  ATMOS_MODES,
  EQ_FREQUENCIES,
  EQ_PRESETS,
  type BusState,
  type FxState,
  type MasterState,
  type StripState,
} from "../types/mixer";
import { StudioSelect } from "./StudioSelect";

interface EqFxRackViewProps {
  buses: BusState[];
  strips: StripState[];
  selectedBusId: number;
  fx: FxState;
  master: MasterState;
  duckerGrDb: number;
  onSelectBus: (id: number) => void;
  onBusChange: (bus: BusState) => void;
  onStripChange: (strip: StripState) => void;
  onFxChange: (fx: FxState) => void;
  onMasterChange: (master: MasterState) => void;
}

export const EqFxRackView: React.FC<EqFxRackViewProps> = ({
  buses,
  strips,
  selectedBusId,
  fx,
  master,
  duckerGrDb,
  onSelectBus,
  onBusChange,
  onStripChange,
  onFxChange,
  onMasterChange,
}) => {
  const bus = buses[selectedBusId] ?? buses[0];
  const bassVal = master.bass_enhancer ?? 0;
  const srsVal = master.srs_wow ?? 0;
  const atmosMode = master.atmos_mode ?? "Off";
  const atmosDepth = master.atmos_depth ?? 5.0;
  const v71Enabled = Boolean(master.surround_71_enabled);
  const v71Room = master.surround_71_room ?? 5.5;
  const spatialAnyActive =
    bassVal > 0.1 || srsVal > 0.1 || atmosMode !== "Off" || v71Enabled;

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
            <div className="flex items-center gap-2 px-2.5 h-8 rounded-lg bg-[#090d16] border border-slate-800">
              <span className="text-[10.5px] font-semibold text-slate-400">Sync Delay:</span>
              <input
                type="range"
                className="studio-range cyan w-24"
                min={0}
                max={300}
                step={5}
                value={bus.sync_delay_ms ?? 0}
                onChange={(e) => onBusChange({ ...bus, sync_delay_ms: Number(e.target.value) })}
              />
              <span className="font-mono text-[10.5px] text-cyan-300 w-12 text-right">
                {Math.round(bus.sync_delay_ms ?? 0)} ms
              </span>
            </div>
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

      {/* Motor Espacial & Psicoacústico Master: Bass Enhancer + SRS WOW HD + Atmos 3D */}
      <div className="rounded-2xl bg-gradient-to-br from-[#141a2b] via-[#101624] to-[#0c101b] border border-cyan-500/35 p-4 flex flex-col gap-3.5 shadow-lg ring-1 ring-white/[0.04]">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800/80 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-cyan-500/15 border border-cyan-400/40 flex items-center justify-center text-cyan-300">
              <Globe size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100 flex items-center gap-2">
                Motor Espacial &amp; Psicoacústico Master
                <span className="px-2 py-0.5 rounded-md bg-cyan-500/15 border border-cyan-400/40 font-mono text-[9.5px] font-bold text-cyan-200">
                  7.1 Virtual • Bass Enhancer • SRS WOW • Atmos 3D
                </span>
              </h2>
              <p className="text-[11px] text-slate-400">
                Processamento DSP em tempo real nas saídas físicas (A1–A5) — otimizado para fones IEM (KZ EDX Pro) e caixas
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            {spatialAnyActive && (
              <button
                type="button"
                onClick={() => onMasterChange({ ...master, bypass_fx: !master.bypass_fx })}
                className={`h-7 px-3 rounded-lg text-[11px] font-bold border transition-all ${
                  master.bypass_fx
                    ? "bg-amber-500/25 border-amber-400 text-amber-100"
                    : "bg-slate-900 border-slate-700 text-slate-300 hover:border-cyan-400"
                }`}
              >
                {master.bypass_fx ? "A/B: ORIGINAL" : "A/B: EFEITOS ON"}
              </button>
            )}
            <button
              type="button"
              onClick={() =>
                onMasterChange({
                  ...master,
                  bass_enhancer: 0,
                  srs_wow: 0,
                  atmos_mode: "Off",
                  atmos_depth: 5.0,
                  surround_71_enabled: false,
                  surround_71_room: 5.5,
                })
              }
              className="h-7 px-2.5 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-700 text-[10.5px] font-semibold text-slate-300"
            >
              Zerar 7.1/3D/Bass
            </button>
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-3">
          {/* 1. Bass Enhancer */}
          <div
            className={`rounded-xl border p-3.5 flex flex-col gap-2.5 transition-all ${
              bassVal > 0.1
                ? "bg-violet-500/10 border-violet-400/55"
                : "bg-[#090d16]/85 border-slate-800"
            }`}
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Waves size={15} className="text-violet-300 shrink-0" />
                <div>
                  <div className="text-xs font-bold text-slate-100">Bass Enhancer</div>
                  <div className="text-[10px] text-slate-400">
                    Harmônicos sub-grave TruBass sem embolar voz
                  </div>
                </div>
              </div>
              <span className="font-mono text-xs font-bold text-violet-300 tabular-nums">
                {bassVal.toFixed(1)}
              </span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={0}
              max={10}
              step={0.2}
              value={bassVal}
              onChange={(e) => onMasterChange({ ...master, bass_enhancer: Number(e.target.value) })}
            />
            <div className="flex gap-1.5">
              {[
                { label: "Off", val: 0 },
                { label: "Suave (3)", val: 3 },
                { label: "Forte (6)", val: 6 },
                { label: "Sub Max (9)", val: 9 },
              ].map((p) => (
                <button
                  key={p.label}
                  type="button"
                  onClick={() => onMasterChange({ ...master, bass_enhancer: p.val })}
                  className="flex-1 h-6 rounded-md bg-slate-900/90 hover:bg-violet-500/20 border border-slate-800 hover:border-violet-400/50 text-[9.5px] font-semibold text-slate-300"
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          {/* 2. SRS WOW HD */}
          <div
            className={`rounded-xl border p-3.5 flex flex-col gap-2.5 transition-all ${
              srsVal > 0.1
                ? "bg-cyan-500/10 border-cyan-400/55"
                : "bg-[#090d16]/85 border-slate-800"
            }`}
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Disc3 size={15} className="text-cyan-300 shrink-0" />
                <div>
                  <div className="text-xs font-bold text-slate-100">SRS WOW HD</div>
                  <div className="text-[10px] text-slate-400">
                    Expansão 3D de palco + Definição FOCUS
                  </div>
                </div>
              </div>
              <span className="font-mono text-xs font-bold text-cyan-300 tabular-nums">
                {srsVal.toFixed(1)}
              </span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={10}
              step={0.2}
              value={srsVal}
              onChange={(e) => onMasterChange({ ...master, srs_wow: Number(e.target.value) })}
            />
            <div className="flex gap-1.5">
              {[
                { label: "Off", val: 0 },
                { label: "Natural (3.5)", val: 3.5 },
                { label: "WOW (6.5)", val: 6.5 },
                { label: "Amplo (9)", val: 9 },
              ].map((p) => (
                <button
                  key={p.label}
                  type="button"
                  onClick={() => onMasterChange({ ...master, srs_wow: p.val })}
                  className="flex-1 h-6 rounded-md bg-slate-900/90 hover:bg-cyan-500/20 border border-slate-800 hover:border-cyan-400/50 text-[9.5px] font-semibold text-slate-300"
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          {/* 3. Atmos 3D Spatial Virtualizer */}
          <div
            className={`rounded-xl border p-3.5 flex flex-col gap-2.5 transition-all ${
              atmosMode !== "Off"
                ? "bg-indigo-500/15 border-indigo-400/60"
                : "bg-[#090d16]/85 border-slate-800"
            }`}
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Globe size={15} className="text-indigo-300 shrink-0" />
                <div>
                  <div className="text-xs font-bold text-slate-100">Atmos 3D Spatial</div>
                  <div className="text-[10px] text-slate-400">
                    Virtualizador Binaural HRTF + Altura 3D
                  </div>
                </div>
              </div>
              <span className="font-mono text-[10.5px] font-bold text-indigo-300">
                {atmosMode === "Off" ? "OFF" : `${Math.round(atmosDepth * 10)}%`}
              </span>
            </div>

            <div className="grid grid-cols-5 gap-1">
              {ATMOS_MODES.map((m) => {
                const active = atmosMode === m.id;
                return (
                  <button
                    key={m.id}
                    type="button"
                    title={m.desc}
                    onClick={() => onMasterChange({ ...master, atmos_mode: m.id })}
                    className={`h-6 px-1 rounded-md text-[9.5px] font-bold border transition-all ${
                      active
                        ? "bg-indigo-500/35 border-indigo-300 text-white"
                        : "bg-slate-900/90 border-slate-800 text-slate-400 hover:text-slate-200"
                    }`}
                  >
                    {m.id === "Off" ? "Off" : m.label.split(" ")[0]}
                  </button>
                );
              })}
            </div>

            <div className="flex items-center gap-2">
              <span className="text-[10px] text-slate-400 shrink-0">Imersão 3D:</span>
              <input
                type="range"
                className="studio-range cyan w-full"
                min={1}
                max={10}
                step={0.5}
                value={atmosDepth}
                onChange={(e) => onMasterChange({ ...master, atmos_depth: Number(e.target.value) })}
              />
            </div>
          </div>

          {/* 4. Virtual 7.1 Surround Binaural Array (Otimizado p/ KZ EDX Pro & Fones) */}
          <div
            className={`lg:col-span-3 rounded-xl border p-3.5 flex flex-col gap-3 transition-all ${
              v71Enabled
                ? "bg-gradient-to-r from-cyan-500/15 via-violet-500/12 to-indigo-500/15 border-cyan-400/65 shadow-[0_0_24px_rgba(34,211,238,0.12)]"
                : "bg-[#090d16]/85 border-slate-800"
            }`}
          >
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <div className="w-8 h-8 rounded-lg bg-cyan-500/20 border border-cyan-400/50 flex items-center justify-center font-mono text-xs font-extrabold text-cyan-200 shrink-0">
                  7.1
                </div>
                <div>
                  <div className="text-xs font-bold text-slate-100 flex items-center gap-2">
                    Surround 7.1 Virtual Binaural (HRTF) — Otimizado para KZ EDX Pro
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Matriz 8 canais virtuais com ITD binaural e sombra de pina traseira — tira o som de &quot;dentro da cabeça&quot; nos fones in-ear
                  </div>
                </div>
              </div>

              <div className="flex items-center gap-2">
                <div className="hidden sm:flex items-center gap-1">
                  {["FL", "C", "FR", "SL", "SR", "RL", "RR", "LFE"].map((ch) => (
                    <span
                      key={ch}
                      className={`px-1.5 py-0.5 rounded font-mono text-[9px] font-bold border ${
                        v71Enabled
                          ? "bg-cyan-500/20 border-cyan-400/50 text-cyan-100"
                          : "bg-slate-900 border-slate-800 text-slate-500"
                      }`}
                    >
                      {ch}
                    </span>
                  ))}
                </div>
                <button
                  type="button"
                  onClick={() =>
                    onMasterChange({ ...master, surround_71_enabled: !v71Enabled })
                  }
                  className={`h-8 px-4 rounded-lg text-xs font-extrabold border transition-all ${
                    v71Enabled
                      ? "bg-cyan-500/35 border-cyan-300 text-white shadow-[0_0_16px_rgba(34,211,238,0.35)]"
                      : "bg-slate-900 border-slate-700 text-slate-300 hover:border-cyan-400"
                  }`}
                >
                  {v71Enabled ? "7.1 VIRTUAL: ATIVO" : "ATIVAR 7.1 VIRTUAL"}
                </button>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <div className="flex items-center gap-2 flex-1 min-w-[220px]">
                <span className="text-[11px] font-semibold text-slate-300 shrink-0">
                  Sala / Abertura 7.1:
                </span>
                <input
                  type="range"
                  className="studio-range cyan w-full"
                  min={1}
                  max={10}
                  step={0.5}
                  value={v71Room}
                  onChange={(e) =>
                    onMasterChange({ ...master, surround_71_room: Number(e.target.value) })
                  }
                />
                <span className="font-mono text-xs font-bold text-cyan-300 w-9 text-right tabular-nums">
                  {v71Room.toFixed(1)}
                </span>
              </div>
              <div className="flex items-center gap-1.5">
                {[
                  { label: "FPS Preciso (3.5)", val: 3.5 },
                  { label: "Estúdio KZ (5.5)", val: 5.5 },
                  { label: "Cinema 7.1 (8.0)", val: 8.0 },
                ].map((p) => (
                  <button
                    key={p.label}
                    type="button"
                    onClick={() =>
                      onMasterChange({
                        ...master,
                        surround_71_enabled: true,
                        surround_71_room: p.val,
                      })
                    }
                    className="h-6 px-2.5 rounded-md bg-slate-900/90 hover:bg-cyan-500/20 border border-slate-700/80 hover:border-cyan-400/60 text-[10px] font-semibold text-slate-200"
                  >
                    {p.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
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
