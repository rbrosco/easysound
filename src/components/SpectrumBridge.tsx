import React, { useEffect, useRef } from "react";
import { Circle, FolderOpen, Pause, Play, Repeat, Square, Waves } from "lucide-react";
import {
  BUS_LABELS,
  type AudioTelemetry,
  type DeckConfig,
  type FxState,
  type TestToneMode,
} from "../types/mixer";
import { StudioSelect } from "./StudioSelect";

interface SpectrumBridgeProps {
  telemetry: AudioTelemetry;
  monitorBus: number;
  recorderBus: number;
  deck: DeckConfig;
  fx: FxState;
  onMonitorBusChange: (busId: number) => void;
  onRecorderBusChange: (busId: number) => void;
  onDeckChange: (next: DeckConfig) => void;
  onDeckOpenFile: () => void;
  onDeckTransport: (action: "play" | "pause" | "toggle" | "stop") => void;
  onToggleRecord: () => void;
  onToggleFxQuick: (which: "reverb" | "delay" | "ducker") => void;
}

function fmtTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const mm = String(Math.floor(s / 60)).padStart(2, "0");
  const ss = String(s % 60).padStart(2, "0");
  return `${mm}:${ss}`;
}

const MONITOR_OPTIONS = [
  { value: "8", label: "MON MASTER" },
  ...BUS_LABELS.map((b, i) => ({ value: String(i), label: `MON ${b}` })),
];

const RECORDER_OPTIONS = [
  { value: "8", label: "MASTER" },
  ...BUS_LABELS.map((b, i) => ({ value: String(i), label: `Bus ${b}` })),
];

const TEST_TONE_OPTIONS = [
  { value: "Off", label: "Teste: Off" },
  { value: "Sine440", label: "Tom 440 Hz" },
  { value: "PinkNoise", label: "Ruído Rosa" },
  { value: "Sweep", label: "Varredura" },
];

export const SpectrumBridge: React.FC<SpectrumBridgeProps> = ({
  telemetry,
  monitorBus,
  recorderBus,
  deck,
  fx,
  onMonitorBusChange,
  onRecorderBusChange,
  onDeckChange,
  onDeckOpenFile,
  onDeckTransport,
  onToggleRecord,
  onToggleFxQuick,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const peaksRef = useRef<number[]>(new Array(48).fill(0));

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    ctx.strokeStyle = "rgba(148, 163, 184, 0.08)";
    ctx.lineWidth = 1;
    for (let y = 18; y < h; y += 20) {
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(w, y);
      ctx.stroke();
    }

    const bars = telemetry.spectrum;
    const n = bars.length || 48;
    const gap = 2.5;
    const barW = (w - gap * (n + 1)) / n;

    const grad = ctx.createLinearGradient(0, h, 0, 8);
    grad.addColorStop(0, "#0284c7");
    grad.addColorStop(0.5, "#06B6D4");
    grad.addColorStop(0.82, "#7C3AED");
    grad.addColorStop(1, "#f43f5e");

    for (let i = 0; i < n; i++) {
      const val = Math.max(0, Math.min(1, bars[i] ?? 0));
      const bh = val * (h - 14);
      const x = gap + i * (barW + gap);
      const y = h - bh;

      ctx.fillStyle = grad;
      ctx.fillRect(x, y, barW, bh);

      const prevPeak = peaksRef.current[i] ?? 0;
      const nextPeak = val >= prevPeak ? val : Math.max(0, prevPeak - 0.015);
      peaksRef.current[i] = nextPeak;
      if (nextPeak > 0.03) {
        ctx.fillStyle = "rgba(248, 250, 252, 0.88)";
        ctx.fillRect(x, h - nextPeak * (h - 14) - 2, barW, 1.5);
      }
    }
  }, [telemetry.spectrum]);

  const toggleDeckRoute = (idx: number) => {
    const routes = [...deck.routes];
    routes[idx] = !routes[idx];
    onDeckChange({ ...deck, routes });
  };

  return (
    <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-2.5 flex flex-col gap-2 shadow-[0_8px_24px_rgba(0,0,0,0.3)] ring-1 ring-white/[0.04]">
      {/* Recessed OLED FFT Spectrum Screen */}
      <div className="relative h-[78px] rounded-xl border border-slate-800 bg-[radial-gradient(ellipse_at_50%_100%,#122036_0%,#060910_100%)] overflow-hidden shadow-inner">
        <div className="absolute top-1.5 inset-x-2 flex items-center justify-between gap-2 z-10 pointer-events-none">
          <div className="flex items-center gap-1.5 pointer-events-auto">
            <span className="w-[86px] text-center shrink-0 font-mono text-[11px] font-bold tabular-nums text-cyan-300 bg-[#060a12]/85 border border-cyan-500/30 px-2 py-0.5 rounded-md">
              {telemetry.monitor_lufs <= -68 ? "-∞" : telemetry.monitor_lufs.toFixed(1)} LUFS
            </span>
            <StudioSelect
              value={String(monitorBus)}
              options={MONITOR_OPTIONS}
              accent="cyan"
              size="xs"
              className="w-[98px] bg-[#060a12]/90"
              onChange={(v) => onMonitorBusChange(Number(v))}
            />
          </div>

          <div className="flex items-center gap-1 pointer-events-auto">
            <button
              type="button"
              onClick={() => onToggleFxQuick("reverb")}
              className={`h-6 px-2 rounded-md text-[9.5px] font-bold border transition-all ${
                fx.reverb.enabled
                  ? "bg-violet-500/20 border-violet-400/70 text-violet-200"
                  : "bg-[#090d16]/90 border-slate-800 text-slate-400 hover:text-slate-200"
              }`}
            >
              Reverb
            </button>
            <button
              type="button"
              onClick={() => onToggleFxQuick("delay")}
              className={`h-6 px-2 rounded-md text-[9.5px] font-bold border transition-all ${
                fx.delay.enabled
                  ? "bg-cyan-500/20 border-cyan-400/70 text-cyan-200"
                  : "bg-[#090d16]/90 border-slate-800 text-slate-400 hover:text-slate-200"
              }`}
            >
              Delay
            </button>
            <button
              type="button"
              onClick={() => onToggleFxQuick("ducker")}
              className={`h-6 min-w-[82px] px-2 rounded-md text-[9.5px] font-bold border tabular-nums transition-all ${
                fx.ducker.enabled
                  ? "bg-indigo-500/20 border-indigo-400/70 text-indigo-200"
                  : "bg-[#090d16]/90 border-slate-800 text-slate-400 hover:text-slate-200"
              }`}
            >
              Auto-Duck{telemetry.ducker_gr_db > 0.3 ? ` -${telemetry.ducker_gr_db.toFixed(0)}` : ""}
            </button>
          </div>
        </div>

        <canvas
          ref={canvasRef}
          width={520}
          height={78}
          className="w-full h-full block"
        />
      </div>

      {/* Tape Deck + WAV Recorder */}
      <div className="rounded-xl bg-[#090d16] border border-slate-800/80 p-2 flex flex-col gap-1.5">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-1 min-w-0 flex-1">
            <button
              type="button"
              onClick={onDeckOpenFile}
              title="Abrir arquivo de áudio (WAV, MP3, FLAC, OGG)"
              className="h-7 w-7 shrink-0 rounded-lg bg-slate-800/80 hover:bg-slate-700 border border-slate-700 flex items-center justify-center text-slate-200"
            >
              <FolderOpen size={13} />
            </button>
            <button
              type="button"
              onClick={() => onDeckTransport("toggle")}
              title="Reproduzir / Pausar"
              className={`h-7 w-7 shrink-0 rounded-lg border flex items-center justify-center transition-colors ${
                telemetry.deck_playing
                  ? "bg-violet-500/25 border-violet-400 text-violet-200"
                  : "bg-slate-800/80 hover:bg-slate-700 border-slate-700 text-slate-200"
              }`}
            >
              {telemetry.deck_playing ? <Pause size={13} /> : <Play size={13} />}
            </button>
            <button
              type="button"
              onClick={() => onDeckTransport("stop")}
              title="Parar"
              className="h-7 w-7 shrink-0 rounded-lg bg-slate-800/80 hover:bg-slate-700 border border-slate-700 flex items-center justify-center text-slate-200"
            >
              <Square size={11} />
            </button>
            <button
              type="button"
              onClick={() => onDeckChange({ ...deck, looping: !deck.looping })}
              title="Loop"
              className={`h-7 w-7 shrink-0 rounded-lg border flex items-center justify-center transition-colors ${
                deck.looping
                  ? "bg-cyan-500/25 border-cyan-400 text-cyan-200"
                  : "bg-slate-800/80 hover:bg-slate-700 border-slate-700 text-slate-400"
              }`}
            >
              <Repeat size={12} />
            </button>
            <span
              className="font-mono text-[10.5px] text-slate-300 truncate ml-1"
              title={deck.title}
            >
              {deck.title}
              {telemetry.deck_duration_sec > 0
                ? ` (${fmtTime(telemetry.deck_position_sec)}/${fmtTime(telemetry.deck_duration_sec)})`
                : ""}
            </span>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <StudioSelect
              value={String(recorderBus)}
              options={RECORDER_OPTIONS}
              accent="amber"
              size="xs"
              className="w-[82px]"
              onChange={(v) => onRecorderBusChange(Number(v))}
            />
            <button
              type="button"
              onClick={onToggleRecord}
              title="Gravar em WAV 32-bit float estéreo"
              className={`h-6 px-2.5 rounded-lg font-mono text-[10px] font-bold flex items-center gap-1.5 border transition-all ${
                telemetry.is_recording
                  ? "bg-rose-500/30 border-rose-500 text-white animate-rec"
                  : "bg-[#151c2c] border-rose-500/40 text-rose-300 hover:bg-rose-500/20"
              }`}
            >
              <Circle size={8} fill="currentColor" />
              {telemetry.is_recording ? fmtTime(telemetry.recording_sec) : "GRAVAR"}
            </button>
          </div>
        </div>

        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-1">
            {BUS_LABELS.map((b, idx) => (
              <button
                key={b}
                type="button"
                onClick={() => toggleDeckRoute(idx)}
                className={`h-5 w-7 rounded font-mono text-[9px] font-bold border transition-all ${
                  deck.routes[idx]
                    ? idx >= 5
                      ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                      : "bg-violet-500/25 border-violet-400 text-violet-100"
                    : "bg-[#111725] border-slate-800 text-slate-500 hover:text-slate-300"
                }`}
              >
                {b}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1.5">
            <Waves size={12} className="text-slate-500" />
            <StudioSelect
              value={deck.test_tone}
              options={TEST_TONE_OPTIONS}
              accent="slate"
              size="xs"
              className="w-[96px]"
              onChange={(v) => onDeckChange({ ...deck, test_tone: v as TestToneMode })}
            />
          </div>
        </div>
      </div>
    </div>
  );
};
