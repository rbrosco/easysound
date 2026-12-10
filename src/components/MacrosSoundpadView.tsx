import React, { useState } from "react";
import { FolderOpen, Play, Plus, Trash2, Volume2, Zap } from "lucide-react";
import {
  BUS_LABELS,
  type MacroAction,
  type MacroButton,
  type SoundpadSlot,
} from "../types/mixer";
import { StudioSelect } from "./StudioSelect";

interface MacrosSoundpadViewProps {
  macros: MacroButton[];
  soundpad: SoundpadSlot[];
  onExecuteMacro: (id: string) => void;
  onSaveMacros: (macros: MacroButton[]) => void;
  onTriggerSoundpad: (slotId: number) => void;
  onUpdateSoundpadSlot: (slot: SoundpadSlot) => void;
  onPickSoundpadFile: (slot: SoundpadSlot) => void;
}

const ACTION_OPTIONS = [
  { value: "ToggleStripMute", label: "Mutar/Desmutar Canal" },
  { value: "ToggleBusMute", label: "Mutar/Desmutar Bus" },
  { value: "SetReverbSend", label: "Ativar Reverb no Canal" },
  { value: "ToggleDucker", label: "Ligar/Desligar Auto-Duck" },
  { value: "TriggerSoundpad", label: "Tocar Slot do Soundpad" },
];

const INDEX_OPTIONS = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => ({
  value: String(i),
  label: `#${i + 1}`,
}));

export const MacrosSoundpadView: React.FC<MacrosSoundpadViewProps> = ({
  macros,
  soundpad,
  onExecuteMacro,
  onSaveMacros,
  onTriggerSoundpad,
  onUpdateSoundpadSlot,
  onPickSoundpadFile,
}) => {
  const [newName, setNewName] = useState("");
  const [newActionType, setNewActionType] = useState<string>("ToggleStripMute");
  const [targetIdx, setTargetIdx] = useState<number>(0);

  const handleAddMacro = () => {
    const trimmed = newName.trim();
    if (!trimmed) return;
    let action: MacroAction;
    switch (newActionType) {
      case "ToggleBusMute":
        action = { type: "ToggleBusMute", bus: targetIdx };
        break;
      case "ToggleDucker":
        action = { type: "ToggleDucker" };
        break;
      case "TriggerSoundpad":
        action = { type: "TriggerSoundpad", slot: targetIdx };
        break;
      case "SetReverbSend":
        action = { type: "SetReverbSend", strip: targetIdx, value: 5.0 };
        break;
      default:
        action = { type: "ToggleStripMute", strip: targetIdx };
    }
    const created: MacroButton = {
      id: `macro-${Date.now()}`,
      name: trimmed,
      subtitle: `${ACTION_OPTIONS.find((a) => a.value === newActionType)?.label ?? newActionType} (#${targetIdx + 1})`,
      color: "#22D3EE",
      shortcut: `M${macros.length + 1}`,
      actions: [action],
    };
    onSaveMacros([...macros, created]);
    setNewName("");
  };

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-4 flex flex-col gap-4">
      {/* Macros Card */}
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 pb-3">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-violet-500/15 border border-violet-500/35 flex items-center justify-center text-violet-300">
              <Zap size={16} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">Macros Programáveis (Atalhos F1 – F6)</h2>
              <p className="text-[11px] text-slate-400">Automatize cenas, mutes e efeitos com um clique ou tecla</p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <input
              placeholder="Nome da macro..."
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              className="h-8 w-40 px-2.5 rounded-lg bg-[#090d16] border border-slate-700/80 text-xs text-slate-100 placeholder:text-slate-500 outline-none focus:border-violet-400"
            />
            <StudioSelect
              value={newActionType}
              options={ACTION_OPTIONS}
              accent="amber"
              size="md"
              className="w-48"
              onChange={setNewActionType}
            />
            <StudioSelect
              value={String(targetIdx)}
              options={INDEX_OPTIONS}
              accent="slate"
              size="md"
              className="w-16"
              onChange={(v) => setTargetIdx(Number(v))}
            />
            <button
              type="button"
              onClick={handleAddMacro}
              className="h-8 px-3 rounded-lg bg-violet-500/20 hover:bg-violet-500/30 border border-violet-400/70 text-violet-200 text-xs font-bold flex items-center gap-1.5"
            >
              <Plus size={13} /> Criar Macro
            </button>
          </div>
        </div>

        <div className="grid grid-cols-3 gap-3">
          {macros.map((m) => (
            <div
              key={m.id}
              style={{ borderLeftColor: m.color }}
              className="rounded-xl bg-gradient-to-br from-[#192234] to-[#111725] border border-slate-800 border-l-4 p-3.5 flex flex-col justify-between gap-3 hover:border-slate-600 transition-colors"
            >
              <div className="flex items-start justify-between gap-2">
                <button
                  type="button"
                  onClick={() => onExecuteMacro(m.id)}
                  className="text-left flex-1 min-w-0"
                >
                  <div className="font-bold text-sm text-slate-100 truncate">{m.name}</div>
                  <div className="text-[11px] text-slate-400 mt-0.5 truncate">{m.subtitle}</div>
                </button>
                <div className="flex items-center gap-1.5 shrink-0">
                  <span className="px-1.5 py-0.5 rounded bg-[#090d16] border border-slate-700 font-mono text-[10px] font-bold text-violet-300">
                    {m.shortcut}
                  </span>
                  <button
                    type="button"
                    onClick={() => onSaveMacros(macros.filter((x) => x.id !== m.id))}
                    className="h-6 w-6 rounded-md bg-slate-900 hover:bg-rose-500/20 border border-slate-800 hover:border-rose-500/50 text-slate-400 hover:text-rose-300 flex items-center justify-center"
                  >
                    <Trash2 size={11} />
                  </button>
                </div>
              </div>
              <button
                type="button"
                onClick={() => onExecuteMacro(m.id)}
                className="self-start h-7 px-3 rounded-lg bg-violet-500/15 hover:bg-violet-500/25 border border-violet-500/45 text-violet-200 text-[11px] font-bold flex items-center gap-1.5"
              >
                <Zap size={11} /> Executar Agora
              </button>
            </div>
          ))}
        </div>
      </div>

      {/* Soundpad Card */}
      <div className="rounded-2xl bg-[#111724] border border-slate-800/90 p-4 flex flex-col gap-3 shadow-lg">
        <div className="flex items-center gap-2.5 border-b border-slate-800 pb-3">
          <div className="w-8 h-8 rounded-xl bg-cyan-500/15 border border-cyan-500/35 flex items-center justify-center text-cyan-300">
            <Volume2 size={16} />
          </div>
          <div>
            <h2 className="text-sm font-bold text-slate-100">
              Soundpad Polifônico (8 Slots — Efeitos Prontos + Arquivos Customizados)
            </h2>
            <p className="text-[11px] text-slate-400">
              Toque efeitos instantâneos em qualquer combinação de saídas A1–A5 e microfones B1–B3
            </p>
          </div>
        </div>

        <div className="grid grid-cols-4 gap-3">
          {soundpad.map((slot) => (
            <div
              key={slot.id}
              style={{ borderTopColor: slot.color }}
              className="rounded-xl bg-gradient-to-b from-[#192234] to-[#101624] border border-slate-800 border-t-[3px] p-3 flex flex-col gap-2"
            >
              <div className="flex items-center justify-between gap-1.5">
                <input
                  className="w-full min-w-0 bg-transparent hover:bg-slate-900/70 focus:bg-[#090d16] rounded px-1.5 py-0.5 text-xs font-bold text-slate-100 outline-none truncate"
                  value={slot.name}
                  onChange={(e) => onUpdateSoundpadSlot({ ...slot, name: e.target.value })}
                />
                <button
                  type="button"
                  onClick={() => onPickSoundpadFile(slot)}
                  title="Carregar WAV/MP3/FLAC/OGG neste pad"
                  className="h-7 w-7 shrink-0 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-700 flex items-center justify-center text-slate-300"
                >
                  <FolderOpen size={12} />
                </button>
              </div>

              <div className="font-mono text-[9.5px] text-slate-400 truncate">
                {slot.file_path
                  ? slot.file_path.split("/").pop()
                  : slot.builtin_sfx
                  ? `Efeito Estúdio: ${slot.builtin_sfx.toUpperCase()}`
                  : "Slot vazio — carregue um áudio"}
              </div>

              <button
                type="button"
                onClick={() => onTriggerSoundpad(slot.id)}
                style={{
                  background: `linear-gradient(180deg, ${slot.color}38 0%, ${slot.color}18 100%)`,
                  borderColor: `${slot.color}aa`,
                }}
                className="h-10 rounded-xl border text-white text-xs font-bold flex items-center justify-center gap-1.5 hover:brightness-110 active:scale-[0.98] transition-all"
              >
                <Play size={13} fill="currentColor" /> TOCAR PAD {slot.id + 1}
              </button>

              <div className="flex items-center gap-2">
                <span className="font-mono text-[10px] text-slate-300 w-9 tabular-nums">
                  {slot.gain_db > 0 ? "+" : ""}
                  {slot.gain_db.toFixed(0)}dB
                </span>
                <input
                  type="range"
                  className="studio-range cyan w-full"
                  min={-24}
                  max={6}
                  step={1}
                  value={slot.gain_db}
                  onChange={(e) => onUpdateSoundpadSlot({ ...slot, gain_db: Number(e.target.value) })}
                />
              </div>

              <div className="grid grid-cols-4 gap-1">
                {BUS_LABELS.map((b, bIdx) => (
                  <button
                    key={b}
                    type="button"
                    onClick={() => {
                      const routes = [...slot.routes];
                      routes[bIdx] = !routes[bIdx];
                      onUpdateSoundpadSlot({ ...slot, routes });
                    }}
                    className={`h-5 rounded font-mono text-[8.5px] font-bold border transition-all ${
                      slot.routes[bIdx]
                        ? bIdx >= 5
                          ? "bg-cyan-500/25 border-cyan-400 text-cyan-100"
                          : "bg-violet-500/25 border-violet-400 text-violet-100"
                        : "bg-[#0b101b] border-slate-800 text-slate-500"
                    }`}
                  >
                    {b}
                  </button>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
