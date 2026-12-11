import React, { useState } from "react";
import { Cpu, Download, Network, RefreshCw, Upload } from "lucide-react";
import type { AudioDevicesSnapshot, AudioTelemetry, MixerState } from "../types/mixer";

interface PatchbayViewProps {
  state: MixerState;
  devices: AudioDevicesSnapshot | null;
  telemetry: AudioTelemetry;
  onRestartVirtualDevices: () => void;
  onExportJson: () => Promise<string>;
  onImportJson: (json: string) => Promise<void>;
}

export const PatchbayView: React.FC<PatchbayViewProps> = ({
  state,
  devices,
  telemetry,
  onRestartVirtualDevices,
  onExportJson,
  onImportJson,
}) => {
  const [jsonText, setJsonText] = useState("");

  const svgW = 860;
  const svgH = 380;
  const leftX = 175;
  const rightX = 685;

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-4 flex flex-col gap-4">
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
        <div className="flex items-center justify-between border-b border-slate-800 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-cyan-500/15 border border-cyan-500/35 flex items-center justify-center text-cyan-300">
              <Network size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">Mapa Visual de Conexões (Patchbay 9×8)</h2>
              <p className="text-[11px] text-slate-400">
                Visualização em tempo real do fluxo de sinal das entradas para os buses A1–A5 e B1–B3
              </p>
            </div>
          </div>
          <span className="font-mono text-[11px] text-slate-300 bg-[#090d16] border border-slate-800 px-3 py-1 rounded-lg">
            {telemetry.sample_rate} Hz • {telemetry.block_size} frames • DSP {telemetry.cpu_load_pct.toFixed(1)}%
          </span>
        </div>

        <div className="rounded-xl bg-[#080c14] border border-slate-800 p-3 shadow-inner">
          <svg viewBox={`0 0 ${svgW} ${svgH}`} className="w-full h-[320px] block">
            {state.strips.map((s, si) => {
              const y1 = 24 + si * 40;
              return s.routes.map((active, bi) => {
                if (!active) return null;
                const y2 = 24 + bi * 40;
                const isVirt = bi >= 5;
                const stroke = s.mute
                  ? "rgba(244,63,94,0.25)"
                  : isVirt
                  ? "rgba(34,211,238,0.72)"
                  : "rgba(245,158,11,0.72)";
                return (
                  <path
                    key={`${si}-${bi}`}
                    d={`M ${leftX} ${y1} C ${leftX + 180} ${y1}, ${rightX - 180} ${y2}, ${rightX} ${y2}`}
                    fill="none"
                    stroke={stroke}
                    strokeWidth={s.mute ? 1.2 : 2.4}
                  />
                );
              });
            })}

            {state.strips.map((s, si) => {
              const y = 24 + si * 40;
              const col = s.is_virtual ? "#06B6D4" : "#7C3AED";
              return (
                <g key={`in-${si}`}>
                  <rect x={12} y={y - 14} width={160} height={28} rx={7} fill="#141c2d" stroke={col} strokeWidth={1.2} />
                  <text x={22} y={y + 4} fill="#f1f5f9" fontSize={11} fontWeight={600} fontFamily="JetBrains Mono, monospace">
                    {s.is_virtual ? (si === 5 ? "VAIO" : si === 6 ? "AUX" : si === 7 ? "VAIO3" : "GAME") : `IN ${si + 1}`}: {s.name.slice(0, 11)}
                  </text>
                  <circle cx={leftX} cy={y} r={4.5} fill={col} />
                </g>
              );
            })}

            {state.buses.map((b, bi) => {
              const y = 24 + bi * 40;
              const col = b.is_virtual ? "#06B6D4" : "#7C3AED";
              return (
                <g key={`bus-${bi}`}>
                  <circle cx={rightX} cy={y} r={4.5} fill={col} />
                  <rect x={rightX + 3} y={y - 14} width={160} height={28} rx={7} fill="#141c2d" stroke={col} strokeWidth={1.2} />
                  <text x={rightX + 13} y={y + 4} fill="#f1f5f9" fontSize={11} fontWeight={600} fontFamily="JetBrains Mono, monospace">
                    {b.label}: {b.name.slice(0, 13)}
                  </text>
                </g>
              );
            })}
          </svg>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-4">
        <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
          <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
            <span className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-slate-100">
              <Cpu size={15} className="text-indigo-400" /> Diagnóstico PipeWire
            </span>
            <button
              type="button"
              onClick={onRestartVirtualDevices}
              className="h-7 px-3 rounded-lg bg-violet-500/20 hover:bg-violet-500/30 border border-violet-400/70 text-violet-200 text-[11px] font-bold flex items-center gap-1.5"
            >
              <RefreshCw size={12} /> Reiniciar Nós Virtuais
            </button>
          </div>
          <div className="flex flex-col gap-2 font-mono text-xs text-slate-300">
            <div>Servidor de Áudio: <strong className="text-slate-100">{devices?.server_name ?? "Detectando..."}</strong></div>
            <div>
              Nós Virtuais:{" "}
              <strong className={devices?.virtual_devices_ready ? "text-indigo-400" : "text-rose-400"}>
                {devices?.virtual_devices_ready ? "ATIVOS (VAIO / AUX / VAIO3 / GAME + Mic B1 / B2 / B3)" : "INATIVOS"}
              </strong>
            </div>
            <div>Entradas Físicas: <strong className="text-slate-100">{(devices?.input_devices ?? []).filter((d) => !d.is_easysound).length}</strong></div>
            <div>Saídas Físicas: <strong className="text-slate-100">{(devices?.output_devices ?? []).filter((d) => !d.is_easysound).length}</strong></div>
            <div className="truncate">Pasta de Gravação WAV: <strong className="text-slate-400">{state.recorder.output_dir}</strong></div>
          </div>
        </div>

        <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
          <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
            <span className="text-xs font-bold uppercase tracking-wider text-slate-100">
              Backup de Presets (JSON)
            </span>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={async () => setJsonText(await onExportJson())}
                className="h-7 px-2.5 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-700 text-[11px] font-semibold text-slate-200 flex items-center gap-1"
              >
                <Download size={12} /> Exportar
              </button>
              <button
                type="button"
                onClick={() => jsonText.trim() && onImportJson(jsonText)}
                className="h-7 px-2.5 rounded-lg bg-cyan-500/20 hover:bg-cyan-500/30 border border-cyan-400/70 text-[11px] font-bold text-cyan-200 flex items-center gap-1"
              >
                <Upload size={12} /> Importar
              </button>
            </div>
          </div>
          <textarea
            value={jsonText}
            onChange={(e) => setJsonText(e.target.value)}
            placeholder="Clique em Exportar para copiar o JSON do seu console ou cole um JSON aqui e clique em Importar..."
            className="w-full h-28 rounded-xl bg-[#090d16] border border-slate-800 p-2.5 font-mono text-[10.5px] text-slate-200 placeholder:text-slate-500 outline-none focus:border-cyan-400 resize-none"
          />
        </div>
      </div>
    </div>
  );
};
