import React from "react";
import { AppWindow, CheckCircle2, Mic, RefreshCw, Speaker, Volume2, VolumeX } from "lucide-react";
import type { AppStreamInfo, AudioDevicesSnapshot } from "../types/mixer";

interface AppRouterViewProps {
  streams: AppStreamInfo[];
  devices: AudioDevicesSnapshot | null;
  onRefresh: () => void;
  onMoveStream: (streamIndex: number, targetSink: string) => void;
  onSetStreamVolume: (streamIndex: number, volPct: number) => void;
  onSetStreamMute: (streamIndex: number, mute: boolean) => void;
  onSetDefaultSink: (sinkName: string) => void;
  onSetDefaultSource: (sourceName: string) => void;
}

const VIRTUAL_TARGETS = [
  { sink: "easysound_vaio", label: "VAIO (PC)" },
  { sink: "easysound_aux", label: "AUX (Discord)" },
  { sink: "easysound_vaio3", label: "VAIO3 (Web/Música)" },
  { sink: "easysound_game", label: "GAME (Jogos)" },
] as const;

export const AppRouterView: React.FC<AppRouterViewProps> = ({
  streams,
  devices,
  onRefresh,
  onMoveStream,
  onSetStreamVolume,
  onSetStreamMute,
  onSetDefaultSink,
  onSetDefaultSource,
}) => {
  const hwSinks = (devices?.output_devices ?? []).filter((d) => !d.is_easysound);

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-4 flex flex-col gap-4">
      {/* System Default Audio Bridge Card */}
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg ring-1 ring-white/[0.04]">
        <div className="flex items-center justify-between border-b border-slate-800/80 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-violet-500/15 border border-violet-500/35 flex items-center justify-center text-violet-300">
              <Speaker size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">Ponte Padrão do PipeWire</h2>
              <p className="text-[11px] text-slate-400">
                Configure a saída padrão do PC e o microfone virtual com 1 clique
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onRefresh}
            className="h-8 px-3 rounded-lg bg-slate-800/80 hover:bg-slate-700 border border-slate-700 text-xs font-semibold text-slate-200 flex items-center gap-1.5"
          >
            <RefreshCw size={13} /> Atualizar Lista
          </button>
        </div>

        <p className="text-xs text-slate-300 leading-relaxed">
          Defina <strong className="text-cyan-300">EasySound VAIO (Saída Principal)</strong> como saída padrão do Linux para que todo áudio do PC entre no mixer, e escolha{" "}
          <strong className="text-cyan-300">EasySound Mic B1 (Microfone Virtual)</strong> como entrada de microfone no Discord, OBS ou Zoom.
        </p>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() => onSetDefaultSink("easysound_vaio")}
            className="h-9 px-3.5 rounded-xl bg-cyan-500/15 hover:bg-cyan-500/25 border border-cyan-500/50 text-cyan-200 text-xs font-semibold flex items-center gap-2 transition-colors"
          >
            <CheckCircle2 size={14} /> Saída Padrão do PC → EasySound VAIO
          </button>
          <button
            type="button"
            onClick={() => onSetDefaultSource("easysound_b1")}
            className="h-9 px-3.5 rounded-xl bg-violet-500/15 hover:bg-violet-500/25 border border-violet-500/50 text-violet-200 text-xs font-semibold flex items-center gap-2 transition-colors"
          >
            <Mic size={14} /> Microfone Padrão → EasySound Mic B1
          </button>
          {hwSinks[0] && (
            <button
              type="button"
              onClick={() => onSetDefaultSink(hwSinks[0].name)}
              className="h-9 px-3.5 rounded-xl bg-slate-800/80 hover:bg-slate-700 border border-slate-700 text-slate-200 text-xs font-semibold transition-colors"
            >
              Restaurar Saída Física → {hwSinks[0].description}
            </button>
          )}
        </div>
      </div>

      {/* Live Application Streams Matrix */}
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg ring-1 ring-white/[0.04]">
        <div className="flex items-center justify-between border-b border-slate-800/80 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-cyan-500/15 border border-cyan-500/35 flex items-center justify-center text-cyan-300">
              <AppWindow size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">
                Roteador de Aplicativos ao Vivo ({streams.length})
              </h2>
              <p className="text-[11px] text-slate-400">
                Direcione cada programa aberto para VAIO (PC), AUX (Discord), VAIO3 (Web/Música) ou GAME (Jogos) em tempo real
              </p>
            </div>
          </div>
        </div>

        {streams.length === 0 ? (
          <div className="py-10 px-6 text-center rounded-xl bg-[#090d16] border border-dashed border-slate-700/80 text-slate-400 text-xs">
            Nenhum aplicativo reproduzindo áudio no momento. Dê play no Firefox, Spotify, Discord, VLC ou em um jogo — ele aparecerá aqui automaticamente.
          </div>
        ) : (
          <div className="flex flex-col gap-2.5">
            {streams.map((st) => (
              <div
                key={st.index}
                className="grid grid-cols-[220px_1fr_175px_auto] items-center gap-3 rounded-xl bg-[#090d16] border border-slate-800/90 px-3.5 py-2.5"
              >
                <div className="min-w-0">
                  <div className="font-bold text-xs text-slate-100 truncate">{st.app_name}</div>
                  <div
                    className="text-[10.5px] text-slate-500 truncate"
                    title={st.media_name || st.binary}
                  >
                    {st.media_name || st.binary || `Stream #${st.index}`}
                  </div>
                </div>

                <div className="flex flex-wrap gap-1.5">
                  {VIRTUAL_TARGETS.map((t) => {
                    const active = st.sink_name === t.sink;
                    return (
                      <button
                        key={t.sink}
                        type="button"
                        onClick={() => onMoveStream(st.index, t.sink)}
                        className={`h-7 px-2.5 rounded-lg text-[11px] font-semibold border transition-all ${
                          active
                            ? "bg-cyan-500/25 border-cyan-400 text-cyan-100 shadow-[0_0_10px_rgba(34,211,238,0.22)]"
                            : "bg-slate-900 border-slate-700/80 text-slate-300 hover:border-slate-500"
                        }`}
                      >
                        {t.label}
                      </button>
                    );
                  })}
                  {hwSinks.map((hw) => {
                    const active = st.sink_name === hw.name;
                    return (
                      <button
                        key={hw.name}
                        type="button"
                        onClick={() => onMoveStream(st.index, hw.name)}
                        title={`Enviar direto para ${hw.description}`}
                        className={`h-7 px-2.5 rounded-lg text-[11px] font-semibold border transition-all ${
                          active
                            ? "bg-violet-500/25 border-violet-400 text-violet-100"
                            : "bg-slate-900 border-slate-700/80 text-slate-400 hover:text-slate-200"
                        }`}
                      >
                        Direto: {hw.description.slice(0, 18)}
                      </button>
                    );
                  })}
                </div>

                <div className="flex items-center gap-2">
                  <Volume2 size={13} className="text-slate-500 shrink-0" />
                  <input
                    type="range"
                    className="studio-range cyan w-full"
                    min={0}
                    max={150}
                    value={st.volume_pct}
                    onChange={(e) => onSetStreamVolume(st.index, Number(e.target.value))}
                  />
                  <span className="font-mono text-[11px] text-slate-300 w-9 text-right tabular-nums">
                    {st.volume_pct}%
                  </span>
                </div>

                <button
                  type="button"
                  onClick={() => onSetStreamMute(st.index, !st.muted)}
                  className={`h-8 w-8 rounded-lg border flex items-center justify-center transition-colors ${
                    st.muted
                      ? "bg-rose-500/25 border-rose-500 text-rose-200"
                      : "bg-slate-900 border-slate-700 text-slate-300 hover:border-slate-500"
                  }`}
                >
                  {st.muted ? <VolumeX size={14} /> : <Volume2 size={14} />}
                </button>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};
