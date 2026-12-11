import React, { useState } from "react";
import {
  Activity,
  AudioWaveform,
  BrainCircuit,
  Gauge,
  Headphones,
  Layers,
  Mic,
  Music,
  RotateCcw,
  ShieldCheck,
  Sliders,
  Sparkles,
  Volume2,
} from "lucide-react";
import {
  AI_FUNCTION,
  DEFAULT_MASTER_AI,
  DEFAULT_STRIP_AI,
  MASTERING_PRESETS,
  type AudioTelemetry,
  type MasterState,
  type MixerState,
  type StripState,
} from "../types/mixer";

interface AiStudioViewProps {
  state: MixerState;
  telemetry: AudioTelemetry;
  onStripToggleAi: (stripId: number, fnIdx: number, enabled: boolean) => void;
  onMasterToggleAi: (fnIdx: number, enabled: boolean) => void;
  onStemGainsChange: (
    stripId: number,
    vocals: number,
    drums: number,
    bass: number,
    other: number
  ) => void;
  onAutoMixTargetChange: (stripId: number, targetDb: number) => void;
  onLoudnessTargetChange: (stripId: number, lufs: number) => void;
  onAutoEqStrengthChange: (stripId: number, strength: number) => void;
  onAdvNoiseStrengthChange: (stripId: number, strength: number) => void;
  onAecDepthChange: (stripId: number, depthDb: number) => void;
  onMasteringChange: (presetIdx: number, strength: number) => void;
  onMasterLoudnessChange: (lufs: number) => void;
  onStripRnnoiseToggle: (strip: StripState) => void;
}

const CLASS_LABELS: Record<number, { label: string; color: string }> = {
  0: { label: "Silêncio / Indefinido", color: "text-slate-400 border-slate-700 bg-slate-900/80" },
  1: { label: "Fala Detectada", color: "text-cyan-200 border-cyan-400/60 bg-cyan-500/20" },
  2: { label: "Música Detectada", color: "text-violet-200 border-violet-400/60 bg-violet-500/20" },
  3: { label: "Ruído Detectado", color: "text-amber-200 border-amber-400/60 bg-amber-500/20" },
};

const stripShortTag = (s: StripState) =>
  s.is_virtual
    ? s.id === 5
      ? "VAIO"
      : s.id === 6
      ? "AUX"
      : s.id === 7
      ? "VAIO3"
      : "GAME"
    : `IN ${s.id + 1}`;

export const AiStudioView: React.FC<AiStudioViewProps> = ({
  state,
  telemetry,
  onStripToggleAi,
  onMasterToggleAi,
  onStemGainsChange,
  onAutoMixTargetChange,
  onLoudnessTargetChange,
  onAutoEqStrengthChange,
  onAdvNoiseStrengthChange,
  onAecDepthChange,
  onMasteringChange,
  onMasterLoudnessChange,
  onStripRnnoiseToggle,
}) => {
  const [selectedStripId, setSelectedStripId] = useState<number>(0);

  const strip = state.strips[selectedStripId] ?? state.strips[0];
  const sAi = strip.ai ?? DEFAULT_STRIP_AI;
  const master: MasterState = state.master;
  const mAi = master.ai ?? DEFAULT_MASTER_AI;

  const stripClassCode = telemetry.strip_ai_class?.[strip.id] ?? 0;
  const classInfo = CLASS_LABELS[stripClassCode] ?? CLASS_LABELS[0];
  const stripLufs = telemetry.strip_ai_lufs?.[strip.id] ?? -70;
  const masterLufs = telemetry.master_ai_lufs ?? telemetry.monitor_lufs ?? -70;
  const masterGainDb = telemetry.master_ai_gain_db ?? 0;

  const activeMasteringPreset =
    MASTERING_PRESETS.find((p) => p.id === mAi.mastering_preset) ?? MASTERING_PRESETS[1];

  const isEnabled = (fnIdx: number) => Boolean(sAi.enabled?.[fnIdx]);
  const isMasterEnabled = (fnIdx: number) => Boolean(mAi.enabled?.[fnIdx]);

  const countStripAi = (s: StripState) => {
    const en = s.ai?.enabled ?? [];
    return en.filter(Boolean).length + (s.rnnoise_enabled ? 1 : 0);
  };

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-5">
      <div className="max-w-6xl mx-auto flex flex-col gap-5">
        {/* Header */}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-violet-500/30 to-cyan-500/20 border border-violet-400/50 flex items-center justify-center text-violet-200 shadow-[0_0_20px_rgba(124,58,237,0.2)]">
              <BrainCircuit size={21} />
            </div>
            <div>
              <h2 className="text-base font-extrabold text-white tracking-tight flex items-center gap-2">
                IA Studio — Motor de Áudio Inteligente
                <span className="px-2 py-0.5 rounded-md bg-violet-500/20 border border-violet-400/40 text-[10px] font-mono font-bold text-violet-200">
                  8 Funções IA • Tempo Real
                </span>
              </h2>
              <p className="text-[11.5px] text-slate-400">
                Processamento DSP em tempo real (48 kHz, zero alocação por bloco) por canal e no barramento MASTER
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <div
              className={`h-8 px-3 rounded-lg border text-[11px] font-bold flex items-center gap-2 ${classInfo.color}`}
            >
              <Activity size={13} />
              <span>{stripShortTag(strip)}:</span>
              <span>{classInfo.label}</span>
            </div>
            <div className="h-8 px-3 rounded-lg bg-[#090d16] border border-slate-800 text-[11px] font-mono text-slate-300 flex items-center gap-1.5">
              <Gauge size={13} className="text-cyan-400" />
              <span>
                {stripLufs > -68 ? `${stripLufs.toFixed(1)} LUFS` : "— LUFS"}
              </span>
            </div>
          </div>
        </div>

        {/* Channel Selector Strip */}
        <div className="rounded-2xl bg-[#0e131f]/90 border border-slate-800/90 p-3 flex flex-col gap-2">
          <div className="flex items-center justify-between text-[10.5px] font-bold uppercase tracking-wider text-slate-400 px-1">
            <span>Selecionar Canal para Configurar IA</span>
            <span className="font-normal normal-case text-slate-500">
              Todas as 9 entradas (incluindo GAME) suportam RNNoise Neural + 7 processadores de IA
            </span>
          </div>
          <div className="grid grid-cols-3 sm:grid-cols-5 lg:grid-cols-9 gap-2">
            {state.strips.map((s) => {
              const active = s.id === selectedStripId;
              const cnt = countStripAi(s);
              return (
                <button
                  key={s.id}
                  type="button"
                  onClick={() => setSelectedStripId(s.id)}
                  className={`h-12 px-2.5 rounded-xl border flex flex-col items-start justify-center gap-0.5 transition-all ${
                    active
                      ? s.is_virtual
                        ? "bg-cyan-500/20 border-cyan-400 text-cyan-100 shadow-[0_0_16px_rgba(34,211,238,0.18)]"
                        : "bg-violet-500/20 border-violet-400 text-violet-100 shadow-[0_0_16px_rgba(124,58,237,0.22)]"
                      : "bg-[#090d16]/80 border-slate-800 text-slate-300 hover:border-slate-600"
                  }`}
                >
                  <div className="w-full flex items-center justify-between gap-1">
                    <span className="font-mono text-[10px] font-bold opacity-85">
                      {stripShortTag(s)}
                    </span>
                    {cnt > 0 && (
                      <span className="px-1.5 py-0.2 rounded-full bg-violet-500/30 border border-violet-400/50 text-[9px] font-mono font-bold text-violet-100">
                        {cnt}
                      </span>
                    )}
                  </div>
                  <span className="text-[11px] font-semibold truncate w-full text-left">
                    {s.name}
                  </span>
                </button>
              );
            })}
          </div>
        </div>

        {/* Per-Strip AI Functions Grid (7 functions + RNNoise quick link) */}
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
          {/* 1. Stem Separation */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.STEM_SEPARATION)
                ? "bg-[#12192a] border-violet-400/60 shadow-[0_0_24px_rgba(124,58,237,0.12)]"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/40 flex items-center justify-center text-violet-300 shrink-0">
                  <Layers size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    1. Separação de Fontes (Stems)
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Remixa Voz, Bateria, Baixo e Outros em tempo real
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.STEM_SEPARATION,
                    !isEnabled(AI_FUNCTION.STEM_SEPARATION)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.STEM_SEPARATION)
                    ? "bg-violet-500/30 border-violet-400 text-violet-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.STEM_SEPARATION) ? "ATIVO" : "OFF"}
              </button>
            </div>

            <div className="grid grid-cols-2 gap-2.5 pt-1">
              {[
                { label: "Voz", val: sAi.stem_vocal_gain, key: "vocals" },
                { label: "Bateria", val: sAi.stem_drums_gain, key: "drums" },
                { label: "Baixo", val: sAi.stem_bass_gain, key: "bass" },
                { label: "Outros", val: sAi.stem_other_gain, key: "other" },
              ].map((stItem) => (
                <div key={stItem.key} className="flex flex-col gap-1">
                  <div className="flex justify-between text-[10.5px]">
                    <span className="text-slate-300 font-medium">{stItem.label}</span>
                    <span className="font-mono text-violet-300">
                      {Math.round(stItem.val * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    className="studio-range w-full"
                    min={0}
                    max={2}
                    step={0.05}
                    value={stItem.val}
                    onChange={(e) => {
                      const v = Number(e.target.value);
                      onStemGainsChange(
                        strip.id,
                        stItem.key === "vocals" ? v : sAi.stem_vocal_gain,
                        stItem.key === "drums" ? v : sAi.stem_drums_gain,
                        stItem.key === "bass" ? v : sAi.stem_bass_gain,
                        stItem.key === "other" ? v : sAi.stem_other_gain
                      );
                    }}
                  />
                </div>
              ))}
            </div>
            <button
              type="button"
              onClick={() => onStemGainsChange(strip.id, 1, 1, 1, 1)}
              className="self-end text-[10px] font-semibold text-slate-400 hover:text-violet-300 flex items-center gap-1"
            >
              <RotateCcw size={11} /> Resetar 100%
            </button>
          </div>

          {/* 2. Intelligent Auto-Mix */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.AUTO_MIX)
                ? "bg-[#12192a] border-cyan-400/60 shadow-[0_0_24px_rgba(34,211,238,0.1)]"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-cyan-500/15 border border-cyan-500/40 flex items-center justify-center text-cyan-300 shrink-0">
                  <Sliders size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    2. Auto-Mixagem Inteligente
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Ajusta ganho automaticamente até o nível alvo com gate de silêncio
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.AUTO_MIX,
                    !isEnabled(AI_FUNCTION.AUTO_MIX)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.AUTO_MIX)
                    ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.AUTO_MIX) ? "ATIVO" : "OFF"}
              </button>
            </div>
            <div className="flex flex-col gap-1.5 pt-2">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">Nível Alvo</span>
                <span className="font-mono text-cyan-300">
                  {sAi.auto_mix_target_db.toFixed(1)} dBFS
                </span>
              </div>
              <input
                type="range"
                className="studio-range cyan w-full"
                min={-36}
                max={-3}
                step={0.5}
                value={sAi.auto_mix_target_db}
                onChange={(e) => onAutoMixTargetChange(strip.id, Number(e.target.value))}
              />
              <div className="text-[10px] text-slate-500">
                Dica: quando &quot;Detecção Fala vs Música&quot; está ligada, o alvo se adapta automaticamente ao conteúdo.
              </div>
            </div>
          </div>

          {/* 3. Speech vs Music Detection */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.SPEECH_MUSIC)
                ? "bg-[#12192a] border-indigo-400/60 shadow-[0_0_24px_rgba(99,102,241,0.12)]"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-indigo-500/15 border border-indigo-500/40 flex items-center justify-center text-indigo-300 shrink-0">
                  <Music size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    3. Detecção Fala vs Música
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Classificador espectral (VAD avançado) para guiar Auto-Mix e Ruído
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.SPEECH_MUSIC,
                    !isEnabled(AI_FUNCTION.SPEECH_MUSIC)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.SPEECH_MUSIC)
                    ? "bg-indigo-500/30 border-indigo-400 text-indigo-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.SPEECH_MUSIC) ? "ATIVO" : "OFF"}
              </button>
            </div>
            <div className="mt-auto rounded-xl bg-[#090d16] border border-slate-800/90 p-3 flex items-center justify-between">
              <span className="text-[10.5px] text-slate-400">Estado em tempo real:</span>
              <span
                className={`px-2.5 py-1 rounded-lg border text-[10.5px] font-bold ${classInfo.color}`}
              >
                {classInfo.label}
              </span>
            </div>
          </div>

          {/* 4. Loudness Normalization (Per Strip) */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.LOUDNESS)
                ? "bg-[#12192a] border-violet-400/60"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/40 flex items-center justify-center text-violet-300 shrink-0">
                  <Gauge size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    4. Normalização de Loudness (LUFS)
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Medição BS.1770 K-Weighted com controle suave de volume
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.LOUDNESS,
                    !isEnabled(AI_FUNCTION.LOUDNESS)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.LOUDNESS)
                    ? "bg-violet-500/30 border-violet-400 text-violet-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.LOUDNESS) ? "ATIVO" : "OFF"}
              </button>
            </div>
            <div className="flex flex-col gap-1.5 pt-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">Alvo LUFS</span>
                <span className="font-mono text-violet-300">
                  {sAi.loudness_target_lufs.toFixed(1)} LUFS
                </span>
              </div>
              <input
                type="range"
                className="studio-range w-full"
                min={-30}
                max={-6}
                step={0.5}
                value={sAi.loudness_target_lufs}
                onChange={(e) => onLoudnessTargetChange(strip.id, Number(e.target.value))}
              />
            </div>
          </div>

          {/* 5. Auto EQ */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.AUTO_EQ)
                ? "bg-[#12192a] border-cyan-400/60"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-cyan-500/15 border border-cyan-500/40 flex items-center justify-center text-cyan-300 shrink-0">
                  <AudioWaveform size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    5. Equalização Automática
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Equilibra graves, médios e agudos dinamicamente por análise espectral
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.AUTO_EQ,
                    !isEnabled(AI_FUNCTION.AUTO_EQ)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.AUTO_EQ)
                    ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.AUTO_EQ) ? "ATIVO" : "OFF"}
              </button>
            </div>
            <div className="flex flex-col gap-1.5 pt-1">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">Intensidade da Correção</span>
                <span className="font-mono text-cyan-300">
                  {Math.round(sAi.auto_eq_strength * 100)}%
                </span>
              </div>
              <input
                type="range"
                className="studio-range cyan w-full"
                min={0}
                max={1}
                step={0.05}
                value={sAi.auto_eq_strength}
                onChange={(e) => onAutoEqStrengthChange(strip.id, Number(e.target.value))}
              />
            </div>
          </div>

          {/* 6. Advanced Noise Suppression + RNNoise */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all ${
              isEnabled(AI_FUNCTION.ADV_NOISE)
                ? "bg-[#12192a] border-violet-400/60"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/40 flex items-center justify-center text-violet-300 shrink-0">
                  <ShieldCheck size={16} />
                </div>
                <div className="min-w-0">
                  <div className="text-xs font-bold text-slate-100">
                    6. Supressão de Ruído Avançada
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Filtro Wiener multibanda + corte de rumble 65 Hz (além do RNNoise)
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() =>
                  onStripToggleAi(
                    strip.id,
                    AI_FUNCTION.ADV_NOISE,
                    !isEnabled(AI_FUNCTION.ADV_NOISE)
                  )
                }
                className={`h-7 px-3 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                  isEnabled(AI_FUNCTION.ADV_NOISE)
                    ? "bg-violet-500/30 border-violet-400 text-violet-100"
                    : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                }`}
              >
                {isEnabled(AI_FUNCTION.ADV_NOISE) ? "ATIVO" : "OFF"}
              </button>
            </div>
            <div className="flex flex-col gap-1.5">
              <div className="flex justify-between text-[11px]">
                <span className="text-slate-300 font-medium">Força de Supressão</span>
                <span className="font-mono text-violet-300">
                  {Math.round(sAi.adv_noise_strength * 100)}%
                </span>
              </div>
              <input
                type="range"
                className="studio-range w-full"
                min={0}
                max={1}
                step={0.05}
                value={sAi.adv_noise_strength}
                onChange={(e) => onAdvNoiseStrengthChange(strip.id, Number(e.target.value))}
              />
            </div>
            <div className="flex items-center justify-between pt-1 border-t border-slate-800/70">
              <span className="text-[10.5px] text-slate-400">RNNoise Neural (OBS)</span>
              <button
                type="button"
                onClick={() => onStripRnnoiseToggle(strip)}
                className={`h-6 px-2.5 rounded-md text-[10px] font-bold border transition-all ${
                  strip.rnnoise_enabled
                    ? "bg-indigo-500/25 border-indigo-400 text-indigo-100"
                    : "bg-slate-900 border-slate-700 text-slate-400"
                }`}
              >
                {strip.rnnoise_enabled ? "RNNOISE ON" : "RNNOISE OFF"}
              </button>
            </div>
          </div>

          {/* 7. Acoustic Echo Cancellation (AEC) */}
          <div
            className={`rounded-2xl border p-4 flex flex-col gap-3 transition-all md:col-span-2 xl:col-span-3 ${
              isEnabled(AI_FUNCTION.AEC)
                ? "bg-[#12192a] border-cyan-400/60"
                : "bg-[#0e131f]/85 border-slate-800/90"
            }`}
          >
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-lg bg-cyan-500/15 border border-cyan-500/40 flex items-center justify-center text-cyan-300 shrink-0">
                  <Mic size={16} />
                </div>
                <div>
                  <div className="text-xs font-bold text-slate-100">
                    7. Cancelamento de Eco Acústico (AEC)
                  </div>
                  <div className="text-[10.5px] text-slate-400">
                    Filtro adaptativo NLMS com detecção de fala simultânea — remove o vazamento das caixas no microfone
                  </div>
                </div>
              </div>
              <div className="flex items-center gap-3">
                <div className="flex items-center gap-2 min-w-[200px]">
                  <span className="text-[10.5px] text-slate-300 font-medium shrink-0">
                    Corte: {sAi.aec_depth_db.toFixed(0)} dB
                  </span>
                  <input
                    type="range"
                    className="studio-range cyan w-full"
                    min={-48}
                    max={-6}
                    step={1}
                    value={sAi.aec_depth_db}
                    onChange={(e) => onAecDepthChange(strip.id, Number(e.target.value))}
                  />
                </div>
                <button
                  type="button"
                  onClick={() =>
                    onStripToggleAi(
                      strip.id,
                      AI_FUNCTION.AEC,
                      !isEnabled(AI_FUNCTION.AEC)
                    )
                  }
                  className={`h-7 px-3.5 rounded-lg text-[10.5px] font-bold border shrink-0 transition-all ${
                    isEnabled(AI_FUNCTION.AEC)
                      ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                      : "bg-slate-900 border-slate-700 text-slate-400 hover:text-slate-200"
                  }`}
                >
                  {isEnabled(AI_FUNCTION.AEC) ? "AEC ATIVO" : "AEC OFF"}
                </button>
              </div>
            </div>
          </div>
        </div>

        {/* 8. MASTER BUS: AI Mastering Chain & Master Loudness */}
        <section className="rounded-2xl border-2 border-violet-500/40 bg-gradient-to-br from-[#161c2e] via-[#101523] to-[#0c101b] p-5 shadow-xl flex flex-col gap-4">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-800/90 pb-3">
            <div className="flex items-center gap-2.5">
              <div className="w-9 h-9 rounded-xl bg-violet-500/25 border border-violet-400/50 flex items-center justify-center text-violet-200">
                <Sparkles size={18} />
              </div>
              <div>
                <h3 className="text-sm font-extrabold text-white flex items-center gap-2">
                  8. Mastering Assistido por IA &amp; Loudness no Barramento MASTER
                </h3>
                <p className="text-[11px] text-slate-400">
                  Aplicado diretamente nas saídas físicas (A1–A5), OBS Mix (B2), analisador e gravador WAV
                </p>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <div className="h-8 px-3 rounded-lg bg-[#080c14] border border-slate-800 font-mono text-[11px] text-slate-300 flex items-center gap-2">
                <Volume2 size={13} className="text-violet-400" />
                <span>{masterLufs > -68 ? `${masterLufs.toFixed(1)} LUFS` : "— LUFS"}</span>
                <span className="text-slate-600">|</span>
                <span className="text-cyan-300">
                  {masterGainDb >= 0 ? `+${masterGainDb.toFixed(1)}` : masterGainDb.toFixed(1)} dB
                </span>
              </div>
              <button
                type="button"
                onClick={() =>
                  onMasterToggleAi(
                    AI_FUNCTION.MASTERING,
                    !isMasterEnabled(AI_FUNCTION.MASTERING)
                  )
                }
                className={`h-8 px-4 rounded-lg text-xs font-extrabold border transition-all ${
                  isMasterEnabled(AI_FUNCTION.MASTERING)
                    ? "bg-violet-500/35 border-violet-300 text-white shadow-[0_0_18px_rgba(124,58,237,0.35)]"
                    : "bg-slate-900 border-slate-700 text-slate-300 hover:border-violet-500/60"
                }`}
              >
                {isMasterEnabled(AI_FUNCTION.MASTERING) ? "MASTERING IA: ATIVO" : "ATIVAR MASTERING IA"}
              </button>
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-[1.5fr_1fr] gap-4">
            {/* Mastering Presets & Strength */}
            <div className="flex flex-col gap-3">
              <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
                {MASTERING_PRESETS.map((preset) => {
                  const active = activeMasteringPreset.id === preset.id;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      onClick={() => onMasteringChange(preset.idx, mAi.mastering_strength)}
                      className={`es-allow-overflow p-2.5 rounded-xl border text-left flex flex-col gap-0.5 transition-all ${
                        active
                          ? "bg-violet-500/25 border-violet-400 text-white shadow-[0_0_14px_rgba(124,58,237,0.2)]"
                          : "bg-[#090d16]/80 border-slate-800 text-slate-300 hover:border-slate-600"
                      }`}
                    >
                      <span className="text-[11.5px] font-bold">{preset.label}</span>
                      <span className="font-mono text-[10px] text-cyan-300">{preset.targetLufs}</span>
                      <span className="text-[9.5px] text-slate-400 truncate w-full">{preset.desc}</span>
                    </button>
                  );
                })}
              </div>

              <div className="rounded-xl bg-[#090d16]/80 border border-slate-800/90 p-3 flex flex-col gap-1.5">
                <div className="flex justify-between text-[11px]">
                  <span className="font-semibold text-slate-300">
                    Intensidade do Mastering (Compressor + EQ Tonal + Limiter)
                  </span>
                  <span className="font-mono text-violet-300">
                    {Math.round(mAi.mastering_strength * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  className="studio-range w-full"
                  min={0}
                  max={1}
                  step={0.05}
                  value={mAi.mastering_strength}
                  onChange={(e) =>
                    onMasteringChange(activeMasteringPreset.idx, Number(e.target.value))
                  }
                />
              </div>
            </div>

            {/* Standalone Master Loudness Normalization */}
            <div className="rounded-xl bg-[#090d16]/80 border border-slate-800/90 p-3.5 flex flex-col justify-between gap-3">
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2">
                  <Headphones size={16} className="text-cyan-400 shrink-0" />
                  <div>
                    <div className="text-xs font-bold text-slate-100">
                      Normalizador de Loudness Master
                    </div>
                    <div className="text-[10px] text-slate-400">
                      Apenas nivela o volume final sem compressão de mastering
                    </div>
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() =>
                    onMasterToggleAi(
                      AI_FUNCTION.LOUDNESS,
                      !isMasterEnabled(AI_FUNCTION.LOUDNESS)
                    )
                  }
                  className={`h-7 px-2.5 rounded-lg text-[10px] font-bold border shrink-0 transition-all ${
                    isMasterEnabled(AI_FUNCTION.LOUDNESS)
                      ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                      : "bg-slate-900 border-slate-700 text-slate-400"
                  }`}
                >
                  {isMasterEnabled(AI_FUNCTION.LOUDNESS) ? "ATIVO" : "OFF"}
                </button>
              </div>

              <div className="flex flex-col gap-1.5">
                <div className="flex justify-between text-[11px]">
                  <span className="text-slate-300 font-medium">Alvo Master LUFS</span>
                  <span className="font-mono text-cyan-300">
                    {mAi.loudness_target_lufs.toFixed(1)} LUFS
                  </span>
                </div>
                <input
                  type="range"
                  className="studio-range cyan w-full"
                  min={-30}
                  max={-6}
                  step={0.5}
                  value={mAi.loudness_target_lufs}
                  onChange={(e) => onMasterLoudnessChange(Number(e.target.value))}
                />
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
};
