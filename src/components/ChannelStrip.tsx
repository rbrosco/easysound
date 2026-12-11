import React from "react";
import {
  Gamepad2,
  Headphones,
  MessageSquare,
  Mic,
  Monitor,
  Music,
  Shield,
  SlidersHorizontal,
  VolumeX,
} from "lucide-react";
import { BUS_LABELS, type AudioDeviceInfo, type StripState } from "../types/mixer";
import { Fader } from "./Fader";
import { IntellipanPad } from "./IntellipanPad";
import { RotaryKnob } from "./RotaryKnob";
import { StudioSelect } from "./StudioSelect";
import { VuMeter } from "./VuMeter";

interface ChannelStripProps {
  strip: StripState;
  inputDevices: AudioDeviceInfo[];
  peakL: number;
  peakR: number;
  grDb: number;
  vadProb?: number;
  activeAppCount?: number;
  sofBusIndex: number | null;
  showAdvancedFx: boolean;
  compact?: boolean;
  onChange: (next: StripState) => void;
  onInspect: (stripId: number) => void;
}

export const ChannelStrip: React.FC<ChannelStripProps> = ({
  strip,
  inputDevices,
  peakL,
  peakR,
  grDb,
  vadProb = 0,
  activeAppCount = 0,
  sofBusIndex,
  showAdvancedFx,
  compact = false,
  onChange,
  onInspect,
}) => {
  const isSof = sofBusIndex !== null;
  const sofIsVirt = sofBusIndex !== null && sofBusIndex >= 5;
  const isSignalHot = Math.max(peakL, peakR) > 0.015;

  const patch = (partial: Partial<StripState>) => {
    onChange({ ...strip, ...partial });
  };

  const toggleRoute = (busIdx: number) => {
    const routes = [...strip.routes];
    routes[busIdx] = !routes[busIdx];
    patch({ routes });
  };

  const activeGain = isSof ? strip.bus_sends_db[sofBusIndex] : strip.gain_db;
  const handleFaderChange = (db: number) => {
    if (isSof) {
      const bus_sends_db = [...strip.bus_sends_db];
      bus_sends_db[sofBusIndex] = db;
      patch({ bus_sends_db });
    } else {
      patch({ gain_db: db });
    }
  };

  const renderIcon = () => {
    if (strip.id === 5) return <Monitor size={14} />;
    if (strip.id === 6) return <MessageSquare size={14} />;
    if (strip.id === 7) return <Music size={14} />;
    if (strip.id === 8) return <Gamepad2 size={14} />;
    if (strip.id === 0) return <Mic size={14} />;
    return <Headphones size={14} />;
  };

  const virtualTag =
    strip.id === 5 ? "VAIO" : strip.id === 6 ? "AUX" : strip.id === 7 ? "VAIO3" : "GAME";
  const aiActiveCount = (strip.ai?.enabled ?? []).filter(Boolean).length;
  const hasDspActive =
    aiActiveCount > 0 ||
    (strip.deesser ?? 0) > 0.1 ||
    (strip.warmth ?? 0) > 0.1 ||
    (strip.sync_delay_ms ?? 0) > 0.5 ||
    strip.compressor > 0.1 ||
    strip.gate > 0.1 ||
    strip.reverb_send > 0.1 ||
    strip.delay_send > 0.1 ||
    strip.hpf_hz > 0 ||
    Math.abs(strip.eq_low) > 0.2 ||
    Math.abs(strip.eq_mid) > 0.2 ||
    Math.abs(strip.eq_high) > 0.2;

  const deviceOptions = [
    { value: "", label: "Sem entrada física" },
    ...inputDevices
      .filter((d) => !d.is_easysound)
      .map((d) => ({
        value: d.name,
        label: d.description,
        sublabel: `${d.channels}ch • ${Math.round(d.sample_rate / 1000)}kHz`,
      })),
  ];

  return (
    <div
      className={`flex-1 flex flex-col min-h-0 rounded-2xl border transition-all duration-150 bg-gradient-to-b from-[#161e2e] to-[#101521] shadow-[0_8px_24px_rgba(0,0,0,0.32)] ring-1 ring-white/[0.04] ${
        compact ? "min-w-[138px] p-2.5 gap-2" : "min-w-[162px] max-w-[215px] p-3 gap-2.5"
      } ${strip.mute ? "opacity-65" : ""} ${
        isSof
          ? sofIsVirt
            ? "border-cyan-400/70 shadow-[0_0_20px_rgba(34,211,238,0.14)]"
            : "border-violet-400/70 shadow-[0_0_20px_rgba(124,58,237,0.14)]"
          : strip.is_virtual
          ? "border-slate-800/90 hover:border-cyan-500/35"
          : "border-slate-800/90 hover:border-violet-500/35"
      }`}
    >
      {/* Top Glowing Accent Bar */}
      <div
        className={`h-1 -mt-1 rounded-full transition-opacity ${
          strip.is_virtual
            ? "bg-gradient-to-r from-cyan-500/40 via-cyan-400 to-cyan-500/40"
            : "bg-gradient-to-r from-violet-500/40 via-violet-400 to-violet-500/40"
        } ${isSignalHot ? "opacity-100 shadow-[0_0_10px_currentColor]" : "opacity-55"}`}
      />

      {/* Strip Header */}
      <div className="flex flex-col gap-2">
        <div className="flex items-center gap-1.5">
          <div
            className={`w-7 h-7 shrink-0 rounded-lg flex items-center justify-center border ${
              strip.is_virtual
                ? "bg-cyan-500/15 text-cyan-300 border-cyan-500/30"
                : "bg-violet-500/15 text-violet-300 border-violet-500/30"
            }`}
          >
            {renderIcon()}
          </div>

          <input
            className="w-full min-w-0 bg-transparent hover:bg-slate-900/70 focus:bg-[#090d15] border border-transparent focus:border-slate-700 rounded-md px-1.5 py-0.5 text-[12.5px] font-bold text-slate-100 outline-none truncate"
            value={strip.name}
            onChange={(e) => patch({ name: e.target.value })}
            aria-label="Nome do Canal"
          />

          <button
            type="button"
            onClick={() => onInspect(strip.id)}
            title="Abrir Painel DSP (Intellipan 2D, EQ, Compressor, Gate, Reverb, Delay)"
            className={`w-7 h-7 shrink-0 rounded-lg flex items-center justify-center border transition-colors ${
              hasDspActive
                ? strip.is_virtual
                  ? "bg-cyan-500/20 border-cyan-400/50 text-cyan-200"
                  : "bg-violet-500/20 border-violet-400/50 text-violet-200"
                : "bg-slate-900/80 border-slate-700/70 text-slate-400 hover:text-slate-100 hover:border-slate-500"
            }`}
          >
            <SlidersHorizontal size={13} />
          </button>
        </div>

        {/* Custom Dark StudioSelect Device Picker (ZERO white GTK native select!) */}
        {!strip.is_virtual ? (
          <div className="flex flex-col gap-1.5">
            <StudioSelect
              value={strip.device_name ?? ""}
              options={deviceOptions}
              placeholder="Sem entrada física"
              accent="amber"
              size="sm"
              className="w-full"
              onChange={(val) => patch({ device_name: val || null })}
            />
            {/* Real-Time RNNoise AI Noise Suppressor Toggle (OBS Quality!) */}
            <button
              type="button"
              onClick={() => patch({ rnnoise_enabled: !strip.rnnoise_enabled })}
              title="Supressor de Ruído Neural RNNoise AI (mesmo motor do OBS Studio: remove ventoinha, teclado e chiado mantendo a voz limpa)"
              className={`h-6 px-2 rounded-lg text-[9.5px] font-bold border flex items-center justify-between transition-all ${
                strip.rnnoise_enabled
                  ? "bg-indigo-500/20 border-indigo-400/70 text-indigo-200 shadow-[0_0_10px_rgba(79,70,229,0.2)]"
                  : "bg-[#0a0e16] border-slate-800 text-slate-400 hover:text-slate-200 hover:border-slate-600"
              }`}
            >
              <span className="flex items-center gap-1">
                <Shield size={11} />
                SUPRESSOR AI
              </span>
              <span className="flex items-center gap-1 font-mono text-[8.5px]">
                {strip.rnnoise_enabled ? (
                  <>
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${
                        vadProb > 0.45
                          ? "bg-indigo-300 shadow-[0_0_6px_#6366F1]"
                          : "bg-indigo-600/70"
                      }`}
                    />
                    {vadProb > 0.45 ? "VOZ" : "ON"}
                  </>
                ) : (
                  "OFF"
                )}
              </span>
            </button>
          </div>
        ) : (
          <div className="h-7 px-2.5 rounded-lg bg-[#090d15] border border-cyan-500/25 flex items-center justify-between text-[10.5px]">
            <span className="font-mono font-bold text-cyan-300">{virtualTag}</span>
            <span className="text-slate-400 font-medium">
              {activeAppCount} {activeAppCount === 1 ? "app ativo" : "apps ativos"}
            </span>
          </div>
        )}
      </div>

      {/* Tone & Dynamics Dials */}
      {showAdvancedFx ? (
        <div className="flex flex-col gap-1.5">
          {!strip.is_virtual ? (
            <IntellipanPad
              mode={strip.intellipan_mode}
              x={strip.pan_x}
              y={strip.pan_y}
              height={58}
              onModeChange={(intellipan_mode) => patch({ intellipan_mode })}
              onChange={(pan_x, pan_y) => patch({ pan_x, pan_y })}
            />
          ) : (
            <div className="flex items-center justify-around bg-[#0a0e17] border border-slate-800/80 rounded-xl py-1.5 px-1">
              <RotaryKnob
                label="GRAVE"
                value={strip.eq_low}
                min={-12}
                max={12}
                defaultValue={0}
                step={0.5}
                color="#06B6D4"
                size={28}
                formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(0)}`}
                onChange={(eq_low) => patch({ eq_low })}
              />
              <RotaryKnob
                label="MÉDIO"
                value={strip.eq_mid}
                min={-12}
                max={12}
                defaultValue={0}
                step={0.5}
                color="#06B6D4"
                size={28}
                formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(0)}`}
                onChange={(eq_mid) => patch({ eq_mid })}
              />
              <RotaryKnob
                label="AGUDO"
                value={strip.eq_high}
                min={-12}
                max={12}
                defaultValue={0}
                step={0.5}
                color="#06B6D4"
                size={28}
                formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(0)}`}
                onChange={(eq_high) => patch({ eq_high })}
              />
            </div>
          )}

          <div className="grid grid-cols-4 gap-0.5 bg-[#0a0e17] border border-slate-800/80 rounded-xl py-1.5 px-1">
            <RotaryKnob label="COMP" value={strip.compressor} min={0} max={10} color="#7C3AED" size={26} onChange={(compressor) => patch({ compressor })} />
            <RotaryKnob label="GATE" value={strip.gate} min={0} max={10} color="#4F46E5" size={26} onChange={(gate) => patch({ gate })} />
            <RotaryKnob label="REV" value={strip.reverb_send} min={0} max={10} color="#a78bfa" size={26} onChange={(reverb_send) => patch({ reverb_send })} />
            <RotaryKnob label="DLY" value={strip.delay_send} min={0} max={10} color="#06B6D4" size={26} onChange={(delay_send) => patch({ delay_send })} />
          </div>
        </div>
      ) : (
        <div className="flex items-center justify-around bg-[#0a0e17] border border-slate-800/80 rounded-xl py-2 px-1 shadow-inner">
          {!strip.is_virtual ? (
            <>
              <RotaryKnob
                label="COMP"
                value={strip.compressor}
                min={0}
                max={10}
                color="#7C3AED"
                size={32}
                onChange={(compressor) => patch({ compressor })}
              />
              <RotaryKnob
                label="GATE"
                value={strip.gate}
                min={0}
                max={10}
                color="#4F46E5"
                size={32}
                onChange={(gate) => patch({ gate })}
              />
            </>
          ) : (
            <>
              <RotaryKnob
                label="GRAVE"
                value={strip.eq_low}
                min={-12}
                max={12}
                step={0.5}
                color="#06B6D4"
                size={32}
                formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(0)}`}
                onChange={(eq_low) => patch({ eq_low })}
              />
              <RotaryKnob
                label="AGUDO"
                value={strip.eq_high}
                min={-12}
                max={12}
                step={0.5}
                color="#06B6D4"
                size={32}
                formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(0)}`}
                onChange={(eq_high) => patch({ eq_high })}
              />
            </>
          )}
        </div>
      )}

      {/* Clear Routing Matrix */}
      <div className="bg-[#0a0e17] border border-slate-800/80 rounded-xl p-2 flex flex-col gap-1.5 shadow-inner">
        <div className="text-[8.5px] font-bold tracking-wider uppercase text-slate-500">
          Ouvir nas Saídas
        </div>
        <div className="grid grid-cols-5 gap-1">
          {BUS_LABELS.slice(0, 5).map((lbl, idx) => (
            <button
              key={lbl}
              type="button"
              onClick={() => toggleRoute(idx)}
              title={`Enviar "${strip.name}" para a saída física ${lbl}`}
              className={`h-6 rounded-md font-mono text-[9.5px] font-bold border transition-all ${
                strip.routes[idx]
                  ? "bg-violet-500/25 border-violet-400 text-violet-200 shadow-[0_0_10px_rgba(245,158,11,0.28)]"
                  : "bg-[#121826] border-slate-800 text-slate-500 hover:text-slate-200 hover:border-slate-600"
              }`}
            >
              {lbl}
            </button>
          ))}
        </div>

        <div className="text-[8.5px] font-bold tracking-wider uppercase text-slate-500 mt-0.5">
          Mic Virtual / Stream
        </div>
        <div className="grid grid-cols-3 gap-1">
          {BUS_LABELS.slice(5, 8).map((lbl, relIdx) => {
            const idx = relIdx + 5;
            return (
              <button
                key={lbl}
                type="button"
                onClick={() => toggleRoute(idx)}
                title={`Enviar "${strip.name}" para o microfone virtual ${lbl}`}
                className={`h-6 rounded-md font-mono text-[9.5px] font-bold border transition-all ${
                  strip.routes[idx]
                    ? "bg-cyan-500/25 border-cyan-400 text-cyan-100 shadow-[0_0_10px_rgba(34,211,238,0.28)]"
                    : "bg-[#121826] border-slate-800 text-slate-500 hover:text-slate-200 hover:border-slate-600"
                }`}
              >
                {lbl}
              </button>
            );
          })}
        </div>
      </div>

      {/* Precision Fader + Stereo LED VU Meter Bay */}
      <div className="flex-1 min-h-[128px] flex items-stretch justify-center gap-2.5 bg-[#080c14] border border-slate-800/90 rounded-xl p-2.5 shadow-inner">
        <Fader
          valueDb={activeGain}
          accent={isSof ? (sofIsVirt ? "cyan" : "amber") : strip.is_virtual ? "cyan" : "amber"}
          showScale={!compact}
          onChange={handleFaderChange}
        />
        <VuMeter peakL={peakL} peakR={peakR} grDb={grDb} />
      </div>

      {/* Tactile Footer Switches */}
      <div className="grid grid-cols-3 gap-1.5">
        <button
          type="button"
          onClick={() => patch({ mono: !strip.mono })}
          className={`h-7 rounded-lg text-[10px] font-bold border transition-all ${
            strip.mono
              ? "bg-cyan-500/20 border-cyan-400 text-cyan-100"
              : "bg-[#111725] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          MONO
        </button>
        <button
          type="button"
          onClick={() => patch({ solo: !strip.solo })}
          className={`h-7 rounded-lg text-[10px] font-bold border transition-all ${
            strip.solo
              ? "bg-violet-500/25 border-violet-400 text-violet-100 shadow-[0_0_10px_rgba(167,139,250,0.3)]"
              : "bg-[#111725] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          SOLO
        </button>
        <button
          type="button"
          onClick={() => patch({ mute: !strip.mute })}
          className={`h-7 rounded-lg text-[10px] font-bold border flex items-center justify-center gap-1 transition-all ${
            strip.mute
              ? "bg-rose-500/25 border-rose-500 text-rose-100 shadow-[0_0_12px_rgba(124,58,237,0.35)]"
              : "bg-[#111725] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          {strip.mute ? <VolumeX size={12} /> : "MUTE"}
        </button>
      </div>
    </div>
  );
};
