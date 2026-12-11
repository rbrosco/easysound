import React from "react";
import { BrainCircuit, Headphones, RotateCcw, Sparkles, Wand2, X } from "lucide-react";
import { AI_FUNCTION, DEFAULT_STRIP_AI, VOICE_PRESETS, type StripState } from "../types/mixer";
import { IntellipanPad } from "./IntellipanPad";

interface StripInspectorModalProps {
  strip: StripState;
  isCalibrating?: boolean;
  calibrationProgress?: number;
  micMonitorTest?: boolean;
  onToggleMicMonitor?: () => void;
  onStartCalibration?: (stripId: number) => void;
  onChange: (next: StripState) => void;
  onToggleAi?: (stripId: number, fnIdx: number, enabled: boolean) => void;
  onOpenAiStudio?: () => void;
  onClose: () => void;
}

const STRIP_AI_ITEMS = [
  { idx: AI_FUNCTION.STEM_SEPARATION, label: "Stems" },
  { idx: AI_FUNCTION.AUTO_MIX, label: "Auto-Mix" },
  { idx: AI_FUNCTION.SPEECH_MUSIC, label: "Fala/Música" },
  { idx: AI_FUNCTION.LOUDNESS, label: "Loudness IA" },
  { idx: AI_FUNCTION.AUTO_EQ, label: "EQ Automático" },
  { idx: AI_FUNCTION.ADV_NOISE, label: "Ruído Avançado" },
  { idx: AI_FUNCTION.AEC, label: "AEC (Eco)" },
];

export const StripInspectorModal: React.FC<StripInspectorModalProps> = ({
  strip,
  isCalibrating = false,
  calibrationProgress = 0,
  micMonitorTest = false,
  onToggleMicMonitor,
  onStartCalibration,
  onChange,
  onToggleAi,
  onOpenAiStudio,
  onClose,
}) => {
  const patch = (p: Partial<StripState>) => onChange({ ...strip, ...p });
  const sAi = strip.ai ?? DEFAULT_STRIP_AI;

  return (
    <div
      className="fixed inset-0 z-50 bg-black/75 backdrop-blur-md flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-[560px] max-h-[88vh] overflow-y-auto rounded-2xl bg-[#111726] border border-slate-700/80 p-5 flex flex-col gap-4 shadow-[0_24px_70px_rgba(0,0,0,0.8)] ring-1 ring-white/10"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between border-b border-slate-800 pb-3">
          <div className="flex items-center gap-2.5">
            <span
              className={`px-2 py-0.5 rounded-md font-mono text-xs font-bold border ${
                strip.is_virtual
                  ? "bg-cyan-500/15 border-cyan-500/40 text-cyan-300"
                  : "bg-violet-500/15 border-violet-500/40 text-violet-300"
              }`}
            >
              {strip.is_virtual
                ? strip.id === 5
                  ? "VAIO"
                  : strip.id === 6
                  ? "AUX"
                  : strip.id === 7
                  ? "VAIO3"
                  : "GAME"
                : `IN ${strip.id + 1}`}
            </span>
            <h2 className="text-sm font-bold text-slate-100">{strip.name} — Ajustes DSP</h2>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => patch({ bypass_fx: !strip.bypass_fx })}
              title="Comparação A/B: alterna instantaneamente entre som Original (sem efeitos) e Processado"
              className={`h-7 px-2.5 rounded-lg text-[10.5px] font-bold border transition-all ${
                strip.bypass_fx
                  ? "bg-amber-500/25 border-amber-400 text-amber-100"
                  : "bg-slate-900 border-slate-700 text-slate-300 hover:border-violet-400"
              }`}
            >
              {strip.bypass_fx ? "A/B: ORIGINAL" : "A/B: PROCESSADO"}
            </button>
            <button
              type="button"
              onClick={onClose}
              className="h-7 w-7 rounded-lg bg-slate-800/80 hover:bg-slate-700 border border-slate-700 flex items-center justify-center text-slate-300"
            >
              <X size={14} />
            </button>
          </div>
        </div>

        {/* Ferramentas Pro de Microfone: Calibrar 5s + Ouvir Minha Voz + Presets de Voz */}
        {!strip.is_virtual && (
          <div className="rounded-xl bg-gradient-to-r from-violet-500/12 via-indigo-500/10 to-cyan-500/12 border border-violet-500/35 p-3 flex flex-col gap-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                {onStartCalibration && (
                  <button
                    type="button"
                    disabled={isCalibrating}
                    onClick={() => onStartCalibration(strip.id)}
                    className={`h-7 px-3 rounded-lg text-[11px] font-bold border flex items-center gap-1.5 transition-all ${
                      isCalibrating
                        ? "bg-cyan-500/30 border-cyan-300 text-white animate-pulse"
                        : "bg-violet-500/25 hover:bg-violet-500/35 border-violet-400 text-violet-100"
                    }`}
                  >
                    <Wand2 size={12} />
                    {isCalibrating
                      ? `Calibrando… Fale normalmente (${Math.round(calibrationProgress * 100)}%)`
                      : "Calibrar Mic Automático (5s)"}
                  </button>
                )}

                {strip.id === 0 && onToggleMicMonitor && (
                  <button
                    type="button"
                    onClick={onToggleMicMonitor}
                    className={`h-7 px-3 rounded-lg text-[11px] font-bold border flex items-center gap-1.5 transition-all ${
                      micMonitorTest
                        ? "bg-amber-500/30 border-amber-400 text-amber-100"
                        : "bg-slate-900 border-slate-700 text-slate-300 hover:border-cyan-400"
                    }`}
                  >
                    <Headphones size={12} />
                    {micMonitorTest ? "Ouvindo Minha Voz (ON)" : "Ouvir Minha Voz (Teste)"}
                  </button>
                )}
              </div>
            </div>

            {isCalibrating && (
              <div className="w-full h-1.5 rounded-full bg-slate-900 overflow-hidden border border-cyan-500/40">
                <div
                  className="h-full bg-gradient-to-r from-violet-500 to-cyan-400 transition-all duration-100"
                  style={{ width: `${Math.round(calibrationProgress * 100)}%` }}
                />
              </div>
            )}

            <div className="flex flex-wrap items-center gap-1.5">
              <span className="text-[10px] font-bold uppercase tracking-wider text-slate-400 flex items-center gap-1 mr-1">
                <Sparkles size={11} className="text-violet-400" /> Presets Voz:
              </span>
              {VOICE_PRESETS.map((vp) => (
                <button
                  key={vp.id}
                  type="button"
                  title={vp.desc}
                  onClick={() => patch(vp.patch)}
                  className="h-6 px-2.5 rounded-md text-[10px] font-semibold bg-[#0a0e17] hover:bg-violet-500/20 border border-slate-700/80 hover:border-violet-400/60 text-slate-200 transition-all"
                >
                  {vp.label}
                </button>
              ))}
            </div>
          </div>
        )}

        {/* RNNoise AI agora disponível em todas as 8 entradas (físicas e virtuais) */}
        <div className="rounded-xl bg-indigo-500/10 border border-indigo-500/35 p-3 flex flex-col gap-2">
          <div className="flex items-center justify-between">
            <div>
              <div className="text-xs font-bold text-indigo-200">
                Supressor de Ruído Neural (RNNoise AI — Qualidade OBS)
              </div>
              <div className="text-[10.5px] text-slate-400">
                Remove ventoinha, ar-condicionado, teclado e chiado em tempo real (48 kHz)
              </div>
            </div>
            <button
              type="button"
              onClick={() => patch({ rnnoise_enabled: !strip.rnnoise_enabled })}
              className={`h-7 px-3 rounded-lg text-xs font-bold border transition-all ${
                strip.rnnoise_enabled
                  ? "bg-indigo-500/25 border-violet-400 text-indigo-100"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              {strip.rnnoise_enabled ? "ATIVO" : "DESLIGADO"}
            </button>
          </div>
          <div className="flex items-center gap-3">
            <span className="text-[11px] font-medium text-slate-300 shrink-0">
              Intensidade: {Math.round((strip.rnnoise_mix ?? 1) * 100)}%
            </span>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={1}
              step={0.05}
              value={strip.rnnoise_mix ?? 1}
              onChange={(e) => patch({ rnnoise_mix: Number(e.target.value) })}
            />
          </div>
        </div>

        {/* Motor IA Rápido do Canal */}
        {onToggleAi && (
          <div className="rounded-xl bg-violet-500/10 border border-violet-500/35 p-3 flex flex-col gap-2">
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-1.5 text-xs font-bold text-violet-200">
                <BrainCircuit size={14} />
                Funções de IA deste Canal
              </div>
              {onOpenAiStudio && (
                <button
                  type="button"
                  onClick={() => {
                    onClose();
                    onOpenAiStudio();
                  }}
                  className="text-[10.5px] font-semibold text-cyan-300 hover:text-cyan-200 underline"
                >
                  Ajustar parâmetros no IA Studio →
                </button>
              )}
            </div>
            <div className="flex flex-wrap gap-1.5">
              {STRIP_AI_ITEMS.map((item) => {
                const active = Boolean(sAi.enabled?.[item.idx]);
                return (
                  <button
                    key={item.idx}
                    type="button"
                    onClick={() => onToggleAi(strip.id, item.idx, !active)}
                    className={`h-7 px-2.5 rounded-lg text-[10.5px] font-bold border transition-all ${
                      active
                        ? "bg-violet-500/30 border-violet-400 text-white"
                        : "bg-slate-900/90 border-slate-700 text-slate-400 hover:text-slate-200"
                    }`}
                  >
                    {item.label}: {active ? "ON" : "OFF"}
                  </button>
                );
              })}
            </div>
          </div>
        )}

        {!strip.is_virtual && (
          <div className="flex flex-col gap-1.5">
            <span className="text-[11px] font-bold uppercase tracking-wider text-slate-400">
              Intellipan 2D (Cor / Modulação / Posição)
            </span>
            <IntellipanPad
              mode={strip.intellipan_mode}
              x={strip.pan_x}
              y={strip.pan_y}
              height={96}
              onModeChange={(intellipan_mode) => patch({ intellipan_mode })}
              onChange={(pan_x, pan_y) => patch({ pan_x, pan_y })}
            />
          </div>
        )}

        <div className="grid grid-cols-2 gap-3.5 bg-[#0a0e17] border border-slate-800/80 rounded-xl p-3.5">
          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Compressor</span>
              <span className="font-mono text-violet-300">{strip.compressor.toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.compressor}
              onChange={(e) => patch({ compressor: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Noise Gate</span>
              <span className="font-mono text-cyan-300">{strip.gate.toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.gate}
              onChange={(e) => patch({ gate: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Envio Reverb</span>
              <span className="font-mono text-violet-300">{strip.reverb_send.toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.reverb_send}
              onChange={(e) => patch({ reverb_send: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Envio Delay</span>
              <span className="font-mono text-cyan-300">{strip.delay_send.toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.delay_send}
              onChange={(e) => patch({ delay_send: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Filtro High-Pass (HPF)</span>
              <span className="font-mono text-violet-300">
                {strip.hpf_hz > 0 ? `${Math.round(strip.hpf_hz)} Hz` : "Off"}
              </span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={0}
              max={300}
              step={5}
              value={strip.hpf_hz}
              onChange={(e) => patch({ hpf_hz: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Denoiser (Chiado)</span>
              <span className="font-mono text-cyan-300">{strip.denoiser.toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.denoiser}
              onChange={(e) => patch({ denoiser: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Teto do Limiter</span>
              <span className="font-mono text-violet-300">{strip.limiter_db.toFixed(1)} dB</span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={-12}
              max={0}
              step={0.1}
              value={strip.limiter_db}
              onChange={(e) => patch({ limiter_db: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Abertura Estéreo</span>
              <span className="font-mono text-cyan-300">{Math.round(strip.stereo_width * 100)}%</span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={2}
              step={0.05}
              value={strip.stereo_width}
              onChange={(e) => patch({ stereo_width: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">De-Esser (Sibilância)</span>
              <span className="font-mono text-violet-300">{(strip.deesser ?? 0).toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.deesser ?? 0}
              onChange={(e) => patch({ deesser: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Warmth / Calor Rádio</span>
              <span className="font-mono text-cyan-300">{(strip.warmth ?? 0).toFixed(1)}</span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={10}
              step={0.1}
              value={strip.warmth ?? 0}
              onChange={(e) => patch({ warmth: Number(e.target.value) })}
            />
          </div>

          <div className="flex flex-col gap-1.5 col-span-2">
            <div className="flex justify-between text-[11px]">
              <span className="font-semibold text-slate-300">Sync Delay / Lip-Sync (Alinhar com Câmera)</span>
              <span className="font-mono text-cyan-300">
                {(strip.sync_delay_ms ?? 0) > 0 ? `${Math.round(strip.sync_delay_ms ?? 0)} ms` : "0 ms (Off)"}
              </span>
            </div>
            <input
              type="range"
              className="studio-range cyan w-full"
              min={0}
              max={300}
              step={5}
              value={strip.sync_delay_ms ?? 0}
              onChange={(e) => patch({ sync_delay_ms: Number(e.target.value) })}
            />
          </div>
        </div>

        {/* 3-Band EQ */}
        <div className="bg-[#0a0e17] border border-slate-800/80 rounded-xl p-3.5 flex flex-col gap-2.5">
          <div className="text-[11px] font-bold uppercase tracking-wider text-slate-400">
            Equalizador de 3 Bandas
          </div>
          <div className="grid grid-cols-3 gap-3">
            {[
              { label: "Graves (120Hz)", key: "eq_low" as const, val: strip.eq_low },
              { label: "Médios (1.1kHz)", key: "eq_mid" as const, val: strip.eq_mid },
              { label: "Agudos (6.5kHz)", key: "eq_high" as const, val: strip.eq_high },
            ].map((b) => (
              <div key={b.key} className="flex flex-col gap-1.5">
                <div className="flex justify-between text-[10.5px]">
                  <span className="text-slate-300">{b.label}</span>
                  <span className="font-mono text-violet-300">
                    {b.val > 0 ? "+" : ""}
                    {b.val.toFixed(1)}
                  </span>
                </div>
                <input
                  type="range"
                  className="studio-range w-full"
                  min={-12}
                  max={12}
                  step={0.5}
                  value={b.val}
                  onChange={(e) => patch({ [b.key]: Number(e.target.value) })}
                />
              </div>
            ))}
          </div>
        </div>

        {/* Switches */}
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => patch({ phase_invert: !strip.phase_invert })}
            className={`px-3 py-1.5 rounded-lg text-[11px] font-semibold border transition-all ${
              strip.phase_invert
                ? "bg-violet-500/20 border-violet-400 text-violet-200"
                : "bg-slate-900 border-slate-700 text-slate-300 hover:border-slate-500"
            }`}
          >
            Inverter Fase (Ø)
          </button>
          <button
            type="button"
            onClick={() => patch({ pre_fader: !strip.pre_fader })}
            className={`px-3 py-1.5 rounded-lg text-[11px] font-semibold border transition-all ${
              strip.pre_fader
                ? "bg-cyan-500/20 border-cyan-400 text-cyan-200"
                : "bg-slate-900 border-slate-700 text-slate-300 hover:border-slate-500"
            }`}
          >
            Pré-Fader
          </button>
          <button
            type="button"
            onClick={() => patch({ duck_enable: !strip.duck_enable })}
            className={`px-3 py-1.5 rounded-lg text-[11px] font-semibold border transition-all ${
              strip.duck_enable
                ? "bg-indigo-500/20 border-violet-400 text-indigo-200"
                : "bg-slate-900 border-slate-700 text-slate-300 hover:border-slate-500"
            }`}
          >
            Auto-Duck Target
          </button>
          <button
            type="button"
            onClick={() => patch({ mute_center: !strip.mute_center })}
            className={`px-3 py-1.5 rounded-lg text-[11px] font-semibold border transition-all ${
              strip.mute_center
                ? "bg-violet-500/20 border-violet-400 text-violet-200"
                : "bg-slate-900 border-slate-700 text-slate-300 hover:border-slate-500"
            }`}
          >
            Karaoke / Cortar Voz
          </button>
          <button
            type="button"
            onClick={() =>
              patch({
                eq_low: 0,
                eq_mid: 0,
                eq_high: 0,
                pan_x: 0,
                pan_y: 0,
                hpf_hz: 0,
                compressor: 0,
                gate: 0,
                denoiser: 0,
                deesser: 0,
                warmth: 0,
                bypass_fx: false,
                sync_delay_ms: 0,
                reverb_send: 0,
                delay_send: 0,
                stereo_width: 1.0,
                bus_sends_db: [0, 0, 0, 0, 0, 0, 0, 0],
              })
            }
            className="ml-auto px-3 py-1.5 rounded-lg text-[11px] font-semibold border bg-rose-500/15 border-rose-500/50 text-rose-200 hover:bg-rose-500/25 flex items-center gap-1.5"
          >
            <RotateCcw size={12} /> Resetar DSP
          </button>
        </div>
      </div>
    </div>
  );
};
