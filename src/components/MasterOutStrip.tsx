import React from "react";
import { BrainCircuit, Globe, Mic, Radio, ShieldCheck, Volume2, VolumeX } from "lucide-react";
import { AI_FUNCTION, type MasterState } from "../types/mixer";
import { Fader } from "./Fader";
import { RotaryKnob } from "./RotaryKnob";
import { VuMeter } from "./VuMeter";

interface MasterOutStripProps {
  master: MasterState;
  peakL: number;
  peakR: number;
  clipped: boolean;
  limiterGrDb?: number;
  onChange: (next: MasterState) => void;
  onOpenAiStudio?: () => void;
  onOpenEqFx?: () => void;
}

export const MasterOutStrip: React.FC<MasterOutStripProps> = ({
  master,
  peakL,
  peakR,
  clipped,
  limiterGrDb = 0,
  onChange,
  onOpenAiStudio,
  onOpenEqFx,
}) => {
  const patch = (p: Partial<MasterState>) => onChange({ ...master, ...p });
  const masterAiActive = Boolean(
    master.ai?.enabled?.[AI_FUNCTION.MASTERING] ||
      master.ai?.enabled?.[AI_FUNCTION.LOUDNESS]
  );
  const spatialActive = Boolean(
    (master.bass_enhancer ?? 0) > 0.1 ||
      (master.srs_wow ?? 0) > 0.1 ||
      (master.atmos_mode && master.atmos_mode !== "Off") ||
      master.surround_71_enabled
  );

  const peakDb = (() => {
    const pk = Math.max(peakL, peakR);
    if (pk <= 0.0008) return "-∞";
    return `${(20 * Math.log10(pk)).toFixed(1)}`;
  })();

  return (
    <div
      className={`flex flex-col min-h-0 rounded-2xl p-3 gap-2 border-2 transition-all bg-gradient-to-b from-[#1e2333] via-[#151a27] to-[#0f131d] ring-1 ring-white/[0.06] ${
        master.mute
          ? "border-rose-500/75 shadow-[0_0_28px_rgba(244,63,94,0.18)]"
          : "border-violet-500/65 shadow-[0_0_32px_rgba(124,58,237,0.14)]"
      }`}
    >
      {/* Master Header Pill */}
      <div className="flex items-center justify-between px-2.5 py-1.5 rounded-xl bg-gradient-to-r from-violet-500/25 to-violet-500/5 border border-violet-500/40">
        <span className="flex items-center gap-1.5 text-xs font-extrabold tracking-widest text-violet-300">
          <Volume2 size={14} />
          MASTER
        </span>
        <span
          className={`w-2.5 h-2.5 rounded-full ${
            clipped ? "bg-rose-500 shadow-[0_0_10px_#f43f5e]" : "bg-indigo-400/70"
          }`}
          title={clipped ? "Limiter atuando no Master" : "Saída Master sem clipping"}
        />
      </div>

      {/* Scope Toggle + OBS / Mic / IA / Spatial Master Output Options */}
      <div className="flex flex-col gap-1">
        <button
          type="button"
          onClick={() => patch({ include_mic_in_master: !master.include_mic_in_master })}
          title="Inclui a voz do Microfone (já com Supressor AI, EQ e Compressor) direto na Saída Master (caixas/fones + Master)"
          className={`h-6 px-2 rounded-lg text-[9.5px] font-bold border flex items-center justify-center gap-1 transition-all ${
            master.include_mic_in_master
              ? "bg-indigo-500/25 border-violet-400 text-indigo-100 shadow-[0_0_10px_rgba(79,70,229,0.22)]"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          <Mic size={10} />
          {master.include_mic_in_master ? "MIC NA SAÍDA: ON" : "+ MIC NA SAÍDA"}
        </button>

        <button
          type="button"
          onClick={() => patch({ send_master_to_obs: !master.send_master_to_obs })}
          title="Envia toda a Saída Master + Microfone para 'EasySound Mic B2 (OBS Studio Mix)' sem eco nos seus fones"
          className={`h-6 px-2 rounded-lg text-[9.5px] font-bold border flex items-center justify-center gap-1 transition-all ${
            master.send_master_to_obs
              ? "bg-cyan-500/25 border-cyan-400 text-cyan-100 shadow-[0_0_10px_rgba(34,211,238,0.22)]"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          <Radio size={10} />
          {master.send_master_to_obs ? "OBS MIX (B2): ON" : "MASTER → OBS"}
        </button>

        <button
          type="button"
          onClick={() => patch({ link_virtual_buses: !master.link_virtual_buses })}
          title="Define se o Fader MASTER controla apenas as saídas físicas (A1–A5) ou também os microfones virtuais (B1–B3)"
          className={`h-5 rounded-md text-[8.5px] font-bold border transition-all ${
            master.link_virtual_buses
              ? "bg-violet-500/20 border-violet-400/60 text-violet-200"
              : "bg-[#0a0e16] border-slate-800/80 text-slate-500 hover:text-slate-300"
          }`}
        >
          {master.link_virtual_buses ? "Fader: A1–A5 + B1–B3" : "Fader: Saídas A1–A5"}
        </button>

        {onOpenAiStudio && (
          <button
            type="button"
            onClick={onOpenAiStudio}
            title="Abrir IA Studio (Mastering IA, Loudness Master, Stems, Auto-Mix, AEC e mais)"
            className={`h-6 px-2 rounded-lg text-[9.5px] font-bold border flex items-center justify-center gap-1 transition-all ${
              masterAiActive
                ? "bg-violet-500/30 border-violet-400 text-violet-100 shadow-[0_0_12px_rgba(124,58,237,0.3)]"
                : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-violet-200 hover:border-violet-500/50"
            }`}
          >
            <BrainCircuit size={10} />
            {masterAiActive ? "MASTER IA: ON" : "IA STUDIO"}
          </button>
        )}

        {onOpenEqFx && (
          <button
            type="button"
            onClick={onOpenEqFx}
            title="Abrir Bass Enhancer, SRS WOW HD e Atmos 3D Spatial em EQ & Efeitos"
            className={`h-6 px-2 rounded-lg text-[9px] font-bold border flex items-center justify-center gap-1 transition-all ${
              spatialActive
                ? "bg-cyan-500/25 border-cyan-400 text-cyan-100 shadow-[0_0_12px_rgba(34,211,238,0.28)]"
                : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-cyan-200 hover:border-cyan-500/50"
            }`}
          >
            <Globe size={10} />
            {master.surround_71_enabled
              ? "7.1 VIRTUAL: ON"
              : spatialActive
              ? "BASS / 3D: ON"
              : "7.1 / BASS / 3D"}
          </button>
        )}
      </div>

      {/* Balance + Peak Readout */}
      <div className="flex items-center justify-between px-2 py-1.5 rounded-xl bg-[#090d16] border border-slate-800/90 shadow-inner">
        <RotaryKnob
          label="BAL"
          value={master.balance}
          min={-1}
          max={1}
          defaultValue={0}
          step={0.05}
          color="#7C3AED"
          size={30}
          formatValue={(v) =>
            Math.abs(v) < 0.04 ? "C" : v < 0 ? `L${Math.round(-v * 100)}` : `R${Math.round(v * 100)}`
          }
          onChange={(balance) => patch({ balance })}
        />
        <div className="flex flex-col items-end">
          <span className="text-[8.5px] font-bold tracking-wider uppercase text-slate-500 tabular-nums">
            {limiterGrDb > 0.2 ? `LIM -${limiterGrDb.toFixed(1)}` : "PICO"}
          </span>
          <span
            className={`font-mono text-xs font-bold tabular-nums ${
              clipped ? "text-amber-300" : "text-indigo-400"
            }`}
          >
            {peakDb}
          </span>
          <span className="text-[8px] font-mono text-slate-500">
            TP {(master.limiter_ceiling_db ?? -0.5).toFixed(1)}dB
          </span>
        </div>
      </div>

      {/* Tall Precision Master Fader + Dual Stereo VU */}
      <div className="flex-1 min-h-[120px] flex items-stretch justify-center gap-2.5 bg-[#070a11] border border-slate-800/90 rounded-xl p-2.5 shadow-inner">
        <Fader
          valueDb={master.gain_db}
          accent="master"
          showScale={true}
          onChange={(gain_db) => patch({ gain_db })}
        />
        <VuMeter peakL={peakL} peakR={peakR} />
      </div>

      {/* DIM / MONO / LIMITER */}
      <div className="grid grid-cols-3 gap-1">
        <button
          type="button"
          onClick={() => patch({ dim: !master.dim })}
          title="DIM: Atenua -20 dB instantaneamente"
          className={`h-7 rounded-lg text-[9.5px] font-bold border transition-all ${
            master.dim
              ? "bg-violet-500/25 border-violet-400 text-violet-100"
              : "bg-[#111725] border-slate-800 text-slate-400 hover:text-slate-100"
          }`}
        >
          DIM
        </button>
        <button
          type="button"
          onClick={() => patch({ mono: !master.mono })}
          title="Somar Master em Mono"
          className={`h-7 rounded-lg text-[9.5px] font-bold border transition-all ${
            master.mono
              ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
              : "bg-[#111725] border-slate-800 text-slate-400 hover:text-slate-100"
          }`}
        >
          MONO
        </button>
        <button
          type="button"
          onClick={() => patch({ limiter_enabled: !master.limiter_enabled })}
          title="True-Peak Lookahead Limiter (1.3ms) — evita distorção mesmo em picos altos"
          className={`h-7 rounded-lg flex items-center justify-center border transition-all ${
            master.limiter_enabled
              ? "bg-indigo-500/20 border-indigo-400/70 text-indigo-200"
              : "bg-[#111725] border-slate-800 text-slate-500 hover:text-slate-200"
          }`}
        >
          <ShieldCheck size={13} />
        </button>
      </div>

      {/* Master A/B Bypass (Original vs Mastering IA / Bass / SRS / Atmos 3D) */}
      {(masterAiActive || spatialActive) && (
        <button
          type="button"
          onClick={() => patch({ bypass_fx: !master.bypass_fx })}
          title="Comparação A/B: ouvir Master Original vs Processado (Mastering IA + Bass + SRS + Atmos 3D)"
          className={`h-6 rounded-lg text-[9.5px] font-bold border transition-all ${
            master.bypass_fx
              ? "bg-amber-500/25 border-amber-400 text-amber-100"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100"
          }`}
        >
          {master.bypass_fx ? "A/B: ORIGINAL (BYPASS)" : "A/B: FX MASTER ATIVO"}
        </button>
      )}

      {/* Hero Broadcast Mute Button */}
      <button
        type="button"
        onClick={() => patch({ mute: !master.mute })}
        className={`h-9 rounded-xl text-[11px] font-extrabold tracking-wider flex items-center justify-center gap-1.5 border transition-all ${
          master.mute
            ? "bg-rose-500/30 border-rose-500 text-white shadow-[0_0_16px_rgba(244,63,94,0.4)]"
            : "bg-[#111725] border-slate-700/80 text-slate-200 hover:bg-rose-500/15 hover:border-rose-500/50 hover:text-rose-200"
        }`}
      >
        {master.mute ? <VolumeX size={14} /> : <Volume2 size={14} />}
        {master.mute ? "MUTADO" : "MUTE MASTER"}
      </button>
    </div>
  );
};
