import React from "react";
import { Sliders, VolumeX } from "lucide-react";
import { BUS_MODES, type BusMode, type BusState } from "../types/mixer";
import { Fader } from "./Fader";
import { StudioSelect } from "./StudioSelect";
import { VuMeter } from "./VuMeter";

interface MasterBusStripProps {
  bus: BusState;
  peakL: number;
  peakR: number;
  clipped: boolean;
  isSofSelected: boolean;
  onSelectSof: (busId: number) => void;
  onOpenEq: (busId: number) => void;
  onChange: (next: BusState) => void;
}

const MODE_OPTIONS = BUS_MODES.map((m) => ({ value: m, label: m }));

export const MasterBusStrip: React.FC<MasterBusStripProps> = ({
  bus,
  peakL,
  peakR,
  clipped,
  isSofSelected,
  onSelectSof,
  onOpenEq,
  onChange,
}) => {
  const patch = (partial: Partial<BusState>) => onChange({ ...bus, ...partial });

  return (
    <div
      className={`flex-1 min-w-[82px] flex flex-col gap-1.5 min-h-0 rounded-xl p-2 border transition-all bg-gradient-to-b from-[#171f30] to-[#101521] shadow-md ${
        isSofSelected
          ? bus.is_virtual
            ? "border-cyan-400 shadow-[0_0_16px_rgba(34,211,238,0.2)]"
            : "border-violet-400 shadow-[0_0_16px_rgba(245,158,11,0.2)]"
          : "border-slate-800/90"
      }`}
    >
      {/* Top Color Accent */}
      <div
        className={`h-0.5 rounded-full ${
          bus.is_virtual ? "bg-cyan-400/80" : "bg-violet-400/80"
        }`}
      />

      {/* Bus Label + Clip LED */}
      <div className="flex items-center justify-between">
        <span
          className={`font-mono text-xs font-extrabold tracking-wide ${
            bus.is_virtual ? "text-cyan-300" : "text-violet-300"
          }`}
        >
          {bus.label}
        </span>
        <span
          className={`w-2 h-2 rounded-full ${
            clipped ? "bg-rose-500 shadow-[0_0_8px_#f43f5e]" : "bg-slate-800"
          }`}
          title={clipped ? "Pico / Clipping" : "Sinal limpo"}
        />
      </div>

      <div className="text-[9.5px] font-medium text-slate-400 truncate" title={bus.name}>
        {bus.name}
      </div>

      {/* MIX (Sends-on-Fader) + EQ */}
      <div className="grid grid-cols-2 gap-1">
        <button
          type="button"
          onClick={() => onSelectSof(bus.id)}
          title="Ajustar sub-mix independente para este Bus (Sends-on-Fader)"
          className={`h-6 rounded-md text-[9.5px] font-bold border transition-all ${
            isSofSelected
              ? bus.is_virtual
                ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                : "bg-violet-500/25 border-violet-400 text-violet-100"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          MIX
        </button>
        <button
          type="button"
          onClick={() => onOpenEq(bus.id)}
          onContextMenu={(e) => {
            e.preventDefault();
            patch({ eq_enabled: !bus.eq_enabled });
          }}
          title="Clique: Editar EQ de 15 bandas | Botão direito: Ligar/Desligar EQ"
          className={`h-6 rounded-md flex items-center justify-center border transition-all ${
            bus.eq_enabled
              ? "bg-cyan-500/20 border-cyan-400 text-cyan-200"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100 hover:border-slate-600"
          }`}
        >
          <Sliders size={11} />
        </button>
      </div>

      {/* Custom Dark Bus Mode Picker */}
      <StudioSelect
        value={bus.mode}
        options={MODE_OPTIONS}
        accent={bus.is_virtual ? "cyan" : "amber"}
        size="xs"
        className="w-full"
        onChange={(m) => patch({ mode: m as BusMode })}
      />

      {/* Fader + Compact Stereo VU */}
      <div className="flex-1 min-h-[100px] flex items-stretch justify-center gap-1.5 bg-[#080c14] border border-slate-800/90 rounded-lg p-1.5 shadow-inner">
        <Fader
          valueDb={bus.gain_db}
          accent={bus.is_virtual ? "cyan" : "amber"}
          showScale={false}
          onChange={(gain_db) => patch({ gain_db })}
        />
        <VuMeter peakL={peakL} peakR={peakR} compact />
      </div>

      {/* Footer Mono / Mute */}
      <div className="grid grid-cols-2 gap-1">
        <button
          type="button"
          onClick={() => patch({ mono: !bus.mono })}
          title="Mono"
          className={`h-6 rounded-md text-[9.5px] font-bold border transition-all ${
            bus.mono
              ? "bg-cyan-500/20 border-cyan-400 text-cyan-100"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100"
          }`}
        >
          M
        </button>
        <button
          type="button"
          onClick={() => patch({ mute: !bus.mute })}
          title="Mutar este Bus"
          className={`h-6 rounded-md text-[9.5px] font-bold border flex items-center justify-center transition-all ${
            bus.mute
              ? "bg-rose-500/25 border-rose-500 text-rose-100"
              : "bg-[#0d121e] border-slate-800 text-slate-400 hover:text-slate-100"
          }`}
        >
          {bus.mute ? <VolumeX size={11} /> : "OFF"}
        </button>
      </div>
    </div>
  );
};
