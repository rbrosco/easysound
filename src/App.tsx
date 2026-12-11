import React, { useCallback, useEffect, useState } from "react";
import {
  AppWindow,
  AudioLines,
  BrainCircuit,
  CheckCircle2,
  Headphones,
  MicOff,
  Network,
  Radio,
  Save,
  Settings,
  Sliders,
  SlidersVertical,
  Sparkles,
  Speaker,
  Zap,
} from "lucide-react";
import { api } from "./api/tauri";
import { AiStudioView } from "./components/AiStudioView";
import { AppRouterView } from "./components/AppRouterView";
import { ChannelStrip } from "./components/ChannelStrip";
import { EqFxRackView } from "./components/EqFxRackView";
import { MacrosSoundpadView } from "./components/MacrosSoundpadView";
import { MasterBusStrip } from "./components/MasterBusStrip";
import { MasterOutStrip } from "./components/MasterOutStrip";
import { PatchbayView } from "./components/PatchbayView";
import { SpectrumBridge } from "./components/SpectrumBridge";
import { StripInspectorModal } from "./components/StripInspectorModal";
import { SettingsView } from "./components/SettingsView";
import { StudioSelect } from "./components/StudioSelect";
import {
  BUS_LABELS,
  DEFAULT_APP_CONFIG,
  DEFAULT_ENABLED_BUSES,
  DEFAULT_ENABLED_STRIPS,
  EMPTY_TELEMETRY,
  KZ_EDX_PRO_PROFILES,
  normalizeAppConfig,
  THEME_PRESETS,
  type AppConfig,
  type AppStreamInfo,
  type AudioDevicesSnapshot,
  type AudioTelemetry,
  type BusState,
  type DeckConfig,
  type FxState,
  type MacroButton,
  type MasterState,
  type MixerState,
  type SoundpadSlot,
  type StripState,
  type ThemeColors,
} from "./types/mixer";

type TabId =
  | "console"
  | "router"
  | "eqfx"
  | "ai"
  | "macros"
  | "patchbay"
  | "settings";
type LayoutMode = "studio" | "potato";

export const App: React.FC = () => {
  const [state, setState] = useState<MixerState | null>(null);
  const [devices, setDevices] = useState<AudioDevicesSnapshot | null>(null);
  const [streams, setStreams] = useState<AppStreamInfo[]>([]);
  const [presets, setPresets] = useState<string[]>([]);
  const [telemetry, setTelemetry] = useState<AudioTelemetry>(EMPTY_TELEMETRY);
  const [appConfig, setAppConfig] = useState<AppConfig>(DEFAULT_APP_CONFIG);

  /* Aplica as cores do tema nas variáveis CSS do :root (sobrepõe console.css sem redesenhar o visual). */
  const applyTheme = useCallback(
    (colors: ThemeColors, themeId: string) => {
      const root = document.documentElement;
      root.style.setProperty("--es-deep-violet", colors.accent);
      root.style.setProperty("--es-deep-violet-light", colors.accent);
      root.style.setProperty("--es-deep-violet-dim", colors.accent);
      root.style.setProperty("--es-royal-indigo-light", colors.accent_hover);
      root.style.setProperty("--es-electric-blue", colors.accent);
      root.style.setProperty("--es-bg-surface", colors.bg_surface);
      root.style.setProperty("--es-bg-panel", colors.bg_panel);
      root.style.setProperty("--es-bg-panel-strong", colors.bg_panel_strong);
      root.style.setProperty("--es-text", colors.text);
      root.style.setProperty("--es-text-dim", colors.text_dim);
      root.style.setProperty("--es-border", colors.border);
      root.setAttribute("data-theme", themeId);
    },
    []
  );

  const [activeTab, setActiveTab] = useState<TabId>("console");
  const [layoutMode, setLayoutMode] = useState<LayoutMode>("studio");
  const [showAdvancedFx, setShowAdvancedFx] = useState<boolean>(false);
  const [selectedHwOutTab, setSelectedHwOutTab] = useState<number>(0);

  const [sofBusId, setSofBusId] = useState<number | null>(null);
  const [inspectStripId, setInspectStripId] = useState<number | null>(null);
  const [eqBusId, setEqBusId] = useState<number>(0);
  const [toast, setToast] = useState<string | null>(null);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    window.setTimeout(() => {
      setToast((prev) => (prev === msg ? null : prev));
    }, 3000);
  }, []);

  const themeColorsFor = (id: string): ThemeColors => {
    const found = THEME_PRESETS.find((t) => t.id === id);
    return found ? found.colors : THEME_PRESETS[0].colors;
  };

  const refreshStreamsAndDevices = useCallback(async () => {
    try {
      const [devs, appList] = await Promise.all([api.getAudioDevices(), api.listAppStreams()]);
      setDevices(devs);
      setStreams(appList);
    } catch (e) {
      console.error("Failed refreshing audio devices/streams", e);
    }
  }, []);

  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        const [st, devs, appList, presetList, cfg] = await Promise.all([
          api.getMixerState(),
          api.getAudioDevices(),
          api.listAppStreams(),
          api.listPresets(),
          api.getAppConfig(),
        ]);
        if (!mounted) return;
        setState(st);
        setDevices(devs);
        setStreams(appList);
        setPresets(presetList);
        const normCfg = normalizeAppConfig(cfg);
        setAppConfig(normCfg);
        const colors =
          normCfg.theme === "custom" && normCfg.custom_theme
            ? normCfg.custom_theme
            : themeColorsFor(normCfg.theme);
        applyTheme(colors, normCfg.theme);
      } catch (e) {
        console.error("Initialization error:", e);
      }
    })();

    const unlistenTel = api.onTelemetry((tel) => {
      if (mounted) setTelemetry(tel);
    });
    const unlistenSync = api.onStateSynced((st) => {
      if (mounted) setState(st);
    });
    const unlistenCal = api.onMicCalibrationDone((res) => {
      if (mounted) {
        notify(
          `Microfone calibrado! Ganho ${res.gain_db >= 0 ? "+" : ""}${res.gain_db.toFixed(1)} dB • Gate ${res.gate.toFixed(1)} • Comp ${res.compressor.toFixed(1)} • De-Esser ${res.deesser.toFixed(1)}`
        );
      }
    });

    const interval = window.setInterval(() => {
      api
        .listAppStreams()
        .then((list) => {
          if (mounted) setStreams(list);
        })
        .catch(() => {});
    }, 3000);

    return () => {
      mounted = false;
      window.clearInterval(interval);
      unlistenTel.then((fn) => fn()).catch(() => {});
      unlistenSync.then((fn) => fn()).catch(() => {});
      unlistenCal.then((fn) => fn()).catch(() => {});
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setSofBusId(null);
        setInspectStripId(null);
        return;
      }
      if (!state) return;
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      const idx = ["F1", "F2", "F3", "F4", "F5", "F6"].indexOf(e.key);
      if (idx >= 0 && state.macros[idx]) {
        e.preventDefault();
        api.executeMacro(state.macros[idx].id).then((next) => {
          setState(next);
          notify(`Macro acionada: ${state.macros[idx].name}`);
        });
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [state, notify]);

  const handleStripChange = useCallback((nextStrip: StripState) => {
    setState((prev) => {
      if (!prev) return prev;
      const strips = [...prev.strips];
      strips[nextStrip.id] = nextStrip;
      return { ...prev, strips };
    });
    api.updateStrip(nextStrip).catch((e) => console.error(e));
  }, []);

  const handleBusChange = useCallback((nextBus: BusState) => {
    setState((prev) => {
      if (!prev) return prev;
      const buses = [...prev.buses];
      buses[nextBus.id] = nextBus;
      return { ...prev, buses };
    });
    api.updateBus(nextBus).catch((e) => console.error(e));
  }, []);

  const handleMasterChange = useCallback((nextMaster: MasterState) => {
    setState((prev) => (prev ? { ...prev, master: nextMaster } : prev));
    api.updateMaster(nextMaster).catch((e) => console.error(e));
  }, []);

  const handleFxChange = useCallback((fx: FxState) => {
    setState((prev) => (prev ? { ...prev, fx } : prev));
    api.updateFx(fx).catch((e) => console.error(e));
  }, []);

  const handleDeckChange = useCallback((deck: DeckConfig) => {
    setState((prev) => (prev ? { ...prev, deck } : prev));
    api.updateDeckConfig(deck).catch((e) => console.error(e));
  }, []);

  const handleStripToggleAi = useCallback(
    (stripId: number, fnIdx: number, enabled: boolean) => {
      api
        .aiSetStripEnabled(stripId, fnIdx, enabled)
        .then((next) => setState(next))
        .catch((e) => notify(`Erro IA: ${String(e)}`));
    },
    [notify]
  );

  const handleMasterToggleAi = useCallback(
    (fnIdx: number, enabled: boolean) => {
      api
        .aiSetMasterEnabled(fnIdx, enabled)
        .then((next) => setState(next))
        .catch((e) => notify(`Erro IA Master: ${String(e)}`));
    },
    [notify]
  );

  const handleDeckOpenFile = useCallback(async () => {
    try {
      const path = await api.pickAudioFile();
      if (!path) return;
      const [title] = await api.deckLoadFile(path);
      const fresh = await api.getMixerState();
      setState(fresh);
      notify(`Carregado no Tape Deck: ${title}`);
    } catch (e) {
      notify(`Erro ao carregar áudio: ${String(e)}`);
    }
  }, [notify]);

  const handleToggleRecord = useCallback(async () => {
    try {
      if (telemetry.is_recording) {
        const saved = await api.recorderStop();
        notify(saved ? `Gravação salva em: ${saved}` : "Gravação finalizada");
      } else {
        const path = await api.recorderStart();
        notify(`Gravando WAV → ${path}`);
      }
    } catch (e) {
      notify(`Erro na gravação: ${String(e)}`);
    }
  }, [telemetry.is_recording, notify]);

  const handleSavePresetPrompt = useCallback(async () => {
    const name = window.prompt(
      "Salvar configuração atual como preset:",
      state?.active_preset ?? "Meu Estúdio"
    );
    if (!name || !name.trim()) return;
    try {
      const list = await api.savePreset(name.trim());
      setPresets(list);
      setState((prev) => (prev ? { ...prev, active_preset: name.trim() } : prev));
      notify(`Preset salvo: ${name.trim()}`);
    } catch (e) {
      notify(`Erro ao salvar preset: ${String(e)}`);
    }
  }, [state?.active_preset, notify]);

  const handleLoadPreset = useCallback(
    async (name: string) => {
      try {
        const next = await api.loadPreset(name);
        setState(next);
        notify(`Preset carregado: ${name}`);
      } catch (e) {
        notify(`Falha ao carregar preset: ${String(e)}`);
      }
    },
    [notify]
  );

  if (!state) {
    return (
      <div className="studio-bg h-full w-full flex items-center justify-center">
        <div className="flex flex-col items-center gap-3">
          <div className="w-12 h-12 rounded-2xl bg-violet-500/15 border border-violet-500/40 flex items-center justify-center text-violet-300 animate-pulse">
            <AudioLines size={24} />
          </div>
          <div className="text-sm font-semibold tracking-wide text-slate-300">
            Inicializando motor DSP EasySound Pro...
          </div>
        </div>
      </div>
    );
  }

  const appCounts: Record<number, number> = {
    5: streams.filter((s) => s.sink_name === "easysound_vaio").length,
    6: streams.filter((s) => s.sink_name === "easysound_aux").length,
    7: streams.filter((s) => s.sink_name === "easysound_vaio3").length,
    8: streams.filter((s) => s.sink_name === "easysound_game").length,
  };

  const enabledStrips = appConfig.enabled_strips ?? DEFAULT_ENABLED_STRIPS;
  const enabledBuses = appConfig.enabled_buses ?? DEFAULT_ENABLED_BUSES;

  const studioStrips = state.strips.filter((s) => enabledStrips[s.id] ?? true);
  const visibleStrips =
    layoutMode === "studio"
      ? studioStrips.length > 0
        ? studioStrips
        : [state.strips[0]]
      : state.strips;

  const studioBuses = state.buses.filter((b) => enabledBuses[b.id] ?? true);
  const visibleBuses =
    layoutMode === "studio"
      ? studioBuses.length > 0
        ? studioBuses
        : [state.buses[0]]
      : state.buses;

  const hwOutputDevices = (devices?.output_devices ?? []).filter((d) => !d.is_easysound);
  const activeHwBus = state.buses[selectedHwOutTab] ?? state.buses[0];

  // Detecta se algum perfil de EQ calibrado do KZ EDX Pro está ativo na saída física selecionada
  const activeKzProfileIdx = activeHwBus.eq_enabled
    ? KZ_EDX_PRO_PROFILES.findIndex((p) =>
        p.bands.every((v, i) => Math.abs((activeHwBus.eq_bands[i] ?? 0) - v) < 0.05)
      )
    : -1;

  const handleCycleKzEdxPro = () => {
    const nextIdx = activeKzProfileIdx + 1;
    if (nextIdx >= KZ_EDX_PRO_PROFILES.length) {
      // Desliga o modo KZ EDX Pro (volta EQ flat/off na saída selecionada)
      handleBusChange({
        ...activeHwBus,
        eq_enabled: false,
        eq_bands: new Array(15).fill(0),
      });
      notify(`Modo KZ EDX Pro desativado em ${activeHwBus.label}`);
      return;
    }
    const profile = KZ_EDX_PRO_PROFILES[nextIdx];
    handleBusChange({
      ...activeHwBus,
      eq_enabled: true,
      limiter_enabled: true,
      eq_bands: [...profile.bands],
    });
    // Garante True-Peak Limiter de proteção auditiva para IEM sensível (112 dB)
    if (!state.master.limiter_enabled || (state.master.limiter_ceiling_db ?? -0.5) > -1.0) {
      handleMasterChange({
        ...state.master,
        limiter_enabled: true,
        limiter_ceiling_db: -1.0,
      });
    }
    notify(`KZ EDX Pro [${profile.short}] ativado em ${activeHwBus.label} — ${profile.desc}`);
  };
  const inspectedStrip = inspectStripId !== null ? state.strips[inspectStripId] : null;
  const vaioIsDefault =
    devices?.output_devices.some((d) => d.name === "easysound_vaio" && d.is_default) ?? false;

  const hwOutOptions = [
    { value: "", label: `Saída ${activeHwBus.label} desligada` },
    ...hwOutputDevices.map((d) => ({
      value: d.name,
      label: d.description,
      sublabel: `${d.channels}ch • ${Math.round(d.sample_rate / 1000)}kHz`,
    })),
  ];

  const presetOptions = presets.map((p) => ({ value: p, label: p }));

  const navItems: { id: TabId; label: string; icon: React.ReactNode }[] = [
    { id: "console", label: "Mixer", icon: <SlidersVertical size={14} /> },
    { id: "router", label: `Apps (${streams.length})`, icon: <AppWindow size={14} /> },
    { id: "eqfx", label: "EQ & Efeitos", icon: <Sliders size={14} /> },
    { id: "ai", label: "IA Studio", icon: <BrainCircuit size={14} /> },
    { id: "macros", label: "Macros & Pads", icon: <Zap size={14} /> },
    { id: "patchbay", label: "Conexões", icon: <Network size={14} /> },
    { id: "settings", label: "Configurações", icon: <Settings size={14} /> },
  ];

  return (
    <div className="studio-bg h-full w-full flex flex-col overflow-hidden text-slate-100">
      {/* Flagship Top Navigation Bar (fixed widths on live readouts -> zero horizontal jitter!) */}
      <header className="h-14 shrink-0 bg-[#0d121d]/90 backdrop-blur-xl border-b border-slate-800/90 px-4 flex items-center justify-between gap-3">
        <div className="flex items-center gap-3 shrink-0">
          <div className="w-9 h-9 rounded-xl bg-gradient-to-br from-violet-500/25 via-indigo-500/15 to-cyan-500/20 border border-violet-500/45 flex items-center justify-center text-violet-300 shadow-[0_0_20px_rgba(124,58,237,0.18)]">
            <AudioLines size={19} />
          </div>
          <div>
            <div className="text-[15px] font-extrabold tracking-tight text-white leading-tight">
              EasySound <span className="text-violet-400">Pro</span>
            </div>
            <div className="text-[10.5px] font-medium text-slate-400">
              Console de Áudio v1.3.0
            </div>
          </div>
        </div>

        <nav className="flex items-center gap-1 bg-[#070a10] p-1 rounded-xl border border-slate-800/90 shrink-0">
          {navItems.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => {
                  setActiveTab(tab.id);
                  if (tab.id === "router" || tab.id === "patchbay") {
                    refreshStreamsAndDevices();
                  }
                }}
                className={`h-8 px-3 rounded-lg text-xs font-semibold flex items-center justify-center gap-1.5 tabular-nums transition-all ${
                  tab.id === "router" ? "min-w-[92px]" : ""
                } ${
                  active
                    ? "bg-gradient-to-b from-slate-700/80 to-slate-800/90 text-white shadow-md ring-1 ring-white/10"
                    : "text-slate-400 hover:text-slate-100 hover:bg-white/[0.04]"
                }`}
              >
                <span className={active ? "text-violet-400" : "text-slate-500"}>{tab.icon}</span>
                {tab.label}
              </button>
            );
          })}
        </nav>

        <div className="flex items-center gap-2 shrink-0">
          <div
            className="h-8 w-[156px] shrink-0 px-2.5 rounded-lg bg-[#080c14] border border-slate-800 flex items-center justify-between font-mono text-[10.5px] text-slate-300 tabular-nums"
            title="Motor DSP Rust em tempo real"
          >
            <span className="flex items-center gap-1.5 shrink-0">
              <span
                className={`w-2 h-2 rounded-full shrink-0 ${
                  telemetry.engine_running
                    ? "bg-indigo-400 shadow-[0_0_8px_#4F46E5]"
                    : "bg-violet-400 shadow-[0_0_8px_#7C3AED]"
                }`}
              />
              <span>{(telemetry.sample_rate / 1000).toFixed(0)}kHz</span>
            </span>
            <span className="text-slate-600">|</span>
            <span className="w-[68px] text-right inline-block shrink-0">
              DSP {telemetry.cpu_load_pct.toFixed(1)}%
            </span>
          </div>

          <StudioSelect
            value={state.active_preset}
            options={presetOptions}
            accent="amber"
            size="md"
            className="w-44"
            onChange={handleLoadPreset}
          />

          <button
            type="button"
            onClick={handleSavePresetPrompt}
            className="h-8 px-3 rounded-lg bg-slate-800/90 hover:bg-slate-700 border border-slate-700 text-xs font-semibold text-slate-100 flex items-center gap-1.5 transition-colors"
          >
            <Save size={13} /> Salvar
          </button>
        </div>
      </header>

      {/* Friendly Mode & Quick Setup Bar */}
      {activeTab === "console" && (
        <div className="shrink-0 px-4 py-2 bg-[#0b101a]/90 border-b border-slate-800/80 flex items-center justify-between gap-3 flex-wrap">
          <div className="flex items-center gap-2.5">
            <div className="inline-flex bg-[#070a10] p-0.5 rounded-xl border border-slate-800">
              <button
                type="button"
                onClick={() => setLayoutMode("studio")}
                className={`h-7 px-3 rounded-lg text-[11px] font-bold transition-all ${
                  layoutMode === "studio"
                    ? "bg-violet-500/20 text-violet-300 border border-violet-500/40 shadow-sm"
                    : "text-slate-400 hover:text-slate-200 border border-transparent"
                }`}
              >
                Modo Studio (Limpo)
              </button>
              <button
                type="button"
                onClick={() => setLayoutMode("potato")}
                className={`h-7 px-3 rounded-lg text-[11px] font-bold transition-all ${
                  layoutMode === "potato"
                    ? "bg-violet-500/20 text-violet-300 border border-violet-500/40 shadow-sm"
                    : "text-slate-400 hover:text-slate-200 border border-transparent"
                }`}
              >
                Modo Potato (9×8 Completo)
              </button>
            </div>

            <button
              type="button"
              onClick={() => setShowAdvancedFx((v) => !v)}
              className={`h-7 px-3 rounded-lg text-[11px] font-semibold border flex items-center gap-1.5 transition-all ${
                showAdvancedFx
                  ? "bg-violet-500/20 border-violet-400/60 text-violet-200"
                  : "bg-slate-900/90 border-slate-700/80 text-slate-300 hover:border-slate-500"
              }`}
            >
              <Sparkles size={12} />
              {showAdvancedFx ? "Ocultar Intellipan/FX" : "Intellipan/FX"}
            </button>

            {/* Botão Tosse (Push-to-Mute instantâneo) */}
            <button
              type="button"
              onPointerDown={() => api.setCoughMute(true).catch(() => {})}
              onPointerUp={() => api.setCoughMute(false).catch(() => {})}
              onPointerLeave={() => {
                if (telemetry.cough_mute_active) api.setCoughMute(false).catch(() => {});
              }}
              onPointerCancel={() => api.setCoughMute(false).catch(() => {})}
              title="Botão Tosse (Push-to-Mute): segure para mutar o microfone instantaneamente (também disponível via atalho global em Configurações)"
              className={`h-7 px-3 rounded-lg text-[11px] font-extrabold border flex items-center gap-1.5 transition-all ${
                telemetry.cough_mute_active
                  ? "bg-rose-500/40 border-rose-400 text-white shadow-[0_0_16px_rgba(244,63,94,0.5)]"
                  : "bg-rose-500/10 hover:bg-rose-500/20 border-rose-500/40 text-rose-200"
              }`}
            >
              <MicOff size={12} />
              {telemetry.cough_mute_active ? "TOSSE: MUTADO!" : "Segurar: Tosse"}
            </button>

            {/* 1-Clique: Ouvir Minha Voz (Teste de retorno) */}
            <button
              type="button"
              onClick={() =>
                handleMasterChange({
                  ...state.master,
                  mic_monitor_test: !state.master.mic_monitor_test,
                })
              }
              title="Retorna sua voz processada nos seus fones para testar efeitos sem mexer nas rotas do OBS"
              className={`h-7 px-3 rounded-lg text-[11px] font-bold border flex items-center gap-1.5 transition-all ${
                state.master.mic_monitor_test
                  ? "bg-amber-500/30 border-amber-400 text-amber-100 shadow-[0_0_14px_rgba(245,158,11,0.3)]"
                  : "bg-slate-900/90 border-slate-700/80 text-slate-300 hover:border-amber-400/60"
              }`}
            >
              <Headphones size={12} />
              {state.master.mic_monitor_test ? "Ouvindo Voz (ON)" : "Ouvir Voz"}
            </button>
          </div>

          <div className="flex items-center gap-2">
            {/* 1-Clique: Modo Fone IEM KZ EDX Pro (alterna Harman -> FPS Passos -> Grave Limpo -> Off) */}
            <button
              type="button"
              onClick={handleCycleKzEdxPro}
              title={`Calibração acústica exclusiva para fones KZ EDX Pro na saída ${activeHwBus.label} (clique para alternar: Harman → FPS Passos → Grave Limpo → Off)`}
              className={`h-7 px-3 rounded-lg text-[11px] font-bold border flex items-center gap-1.5 transition-all ${
                activeKzProfileIdx >= 0
                  ? "bg-cyan-500/25 border-cyan-400 text-cyan-100 shadow-[0_0_14px_rgba(34,211,238,0.28)]"
                  : "bg-slate-900/90 hover:bg-cyan-500/15 border-slate-700/80 hover:border-cyan-500/50 text-slate-200"
              }`}
            >
              <Headphones size={12} />
              {activeKzProfileIdx >= 0
                ? `KZ EDX Pro: ${KZ_EDX_PRO_PROFILES[activeKzProfileIdx].short}`
                : "Modo KZ EDX Pro"}
            </button>

            {/* 1-Clique: Surround 7.1 Virtual Binaural (HRTF p/ KZ EDX Pro e Fones) */}
            <button
              type="button"
              onClick={() => {
                const next = !state.master.surround_71_enabled;
                handleMasterChange({ ...state.master, surround_71_enabled: next });
                notify(
                  next
                    ? "Surround 7.1 Virtual Binaural (HRTF) ATIVADO para seus fones!"
                    : "Surround 7.1 Virtual desativado (Estéreo original)"
                );
              }}
              title="Ativa som Surround 7.1 Virtual Binaural (FL/C/FR/SL/SR/RL/RR/LFE) otimizado para fones in-ear KZ EDX Pro"
              className={`h-7 px-3 rounded-lg text-[11px] font-extrabold border flex items-center gap-1.5 transition-all ${
                state.master.surround_71_enabled
                  ? "bg-indigo-500/35 border-cyan-300 text-white shadow-[0_0_16px_rgba(34,211,238,0.32)]"
                  : "bg-slate-900/90 hover:bg-indigo-500/20 border-slate-700/80 hover:border-cyan-400/60 text-slate-200"
              }`}
            >
              <span>7.1</span>
              {state.master.surround_71_enabled ? "ON" : "Virtual"}
            </button>

            <button
              type="button"
              onClick={async () => {
                await handleLoadPreset("OBS Studio Pro");
                notify(
                  "Modo OBS Studio ativado! No OBS escolha 'EasySound Mic B1' (só voz limpa AI) ou 'EasySound Mic B2' (mesa completa + voz)."
                );
              }}
              className={`h-7 px-3 rounded-lg text-[11px] font-bold border flex items-center gap-1.5 transition-colors ${
                state.active_preset === "OBS Studio Pro"
                  ? "bg-violet-500/25 border-violet-400 text-violet-100"
                  : "bg-violet-500/15 hover:bg-violet-500/25 border-violet-500/45 text-violet-200"
              }`}
              title="Configura instantaneamente RNNoise AI no Microfone + Mix para OBS Studio (B1 = Voz limpa, B2 = Mesa Completa)"
            >
              <Radio size={12} /> Modo OBS Studio
            </button>

            {!vaioIsDefault ? (
              <button
                type="button"
                onClick={async () => {
                  await api.setDefaultSink("easysound_vaio");
                  await refreshStreamsAndDevices();
                  notify("Saída padrão do PC conectada ao EasySound VAIO!");
                }}
                className="h-7 px-3 rounded-lg bg-indigo-500/15 hover:bg-indigo-500/25 border border-indigo-500/50 text-indigo-200 text-[11px] font-bold flex items-center gap-1.5 transition-colors"
              >
                <CheckCircle2 size={13} /> Conectar Som do PC ao Mixer (VAIO)
              </button>
            ) : (
              <span className="h-7 px-3 rounded-lg bg-indigo-500/10 border border-indigo-500/30 text-indigo-300 text-[11px] font-semibold flex items-center gap-1.5">
                <CheckCircle2 size={13} /> Som do PC ativo no canal VAIO
              </span>
            )}
          </div>
        </div>
      )}

      {/* Main Content Workspace */}
      <main className="flex-1 min-h-0 flex flex-col overflow-hidden relative">
        {activeTab === "console" && sofBusId !== null && (
          <div
            className={`shrink-0 px-4 py-2 border-b flex items-center justify-between text-xs font-semibold ${
              sofBusId >= 5
                ? "bg-cyan-500/15 border-cyan-400/60 text-cyan-100"
                : "bg-violet-500/15 border-violet-400/60 text-violet-100"
            }`}
          >
            <span>
              Modo MIX por Saída ativo — os faders estão ajustando o volume exclusivo enviado para{" "}
              <strong className="underline">
                {BUS_LABELS[sofBusId]} ({state.buses[sofBusId].name})
              </strong>
            </span>
            <button
              type="button"
              onClick={() => setSofBusId(null)}
              className="h-7 px-3 rounded-lg bg-slate-900/90 border border-slate-700 text-slate-100 text-[11px] font-bold"
            >
              Sair do Modo MIX (ESC)
            </button>
          </div>
        )}

        {activeTab === "console" && (
          <div
            className={`flex-1 min-h-0 grid gap-3 p-3 overflow-hidden ${
              layoutMode === "potato"
                ? "grid-cols-[minmax(600px,1.55fr)_minmax(520px,1.1fr)]"
                : "grid-cols-[minmax(520px,1.4fr)_minmax(500px,1.15fr)]"
            }`}
          >
            {/* LEFT: Input Channels Deck */}
            <section className="flex flex-col min-h-0 rounded-2xl bg-[#0e131f]/90 border border-slate-800/90 overflow-hidden shadow-xl ring-1 ring-white/[0.04]">
              <div className="h-9 shrink-0 px-3.5 bg-[#131a29]/90 border-b border-slate-800/90 flex items-center justify-between text-[11px] font-bold uppercase tracking-wider">
                <span className="flex items-center gap-2">
                  <span className="text-violet-400">Entradas Físicas</span>
                  <span className="text-slate-600">•</span>
                  <span className="text-cyan-400">Canais Virtuais (VAIO / AUX / VAIO3 / GAME)</span>
                </span>
                <span className="text-[10px] font-medium normal-case text-slate-400">
                  Clique no botão de sliders em qualquer canal para abrir o DSP completo
                </span>
              </div>

              <div className="flex-1 min-h-0 flex gap-2.5 p-2.5 overflow-x-auto overflow-y-hidden">
                {visibleStrips.map((strip) => (
                  <ChannelStrip
                    key={strip.id}
                    strip={strip}
                    inputDevices={devices?.input_devices ?? []}
                    peakL={telemetry.strip_peaks_l[strip.id] ?? 0}
                    peakR={telemetry.strip_peaks_r[strip.id] ?? 0}
                    grDb={telemetry.strip_gr_db[strip.id] ?? 0}
                    vadProb={telemetry.strip_vad?.[strip.id] ?? 0}
                    activeAppCount={appCounts[strip.id] ?? 0}
                    sofBusIndex={sofBusId}
                    showAdvancedFx={showAdvancedFx}
                    compact={layoutMode === "potato"}
                    onChange={handleStripChange}
                    onInspect={setInspectStripId}
                  />
                ))}
              </div>
            </section>

            {/* RIGHT: Spectrum Bridge + Buses + Dedicated MASTER OUT */}
            <section className="flex flex-col min-h-0 gap-3">
              <SpectrumBridge
                telemetry={telemetry}
                monitorBus={state.monitor_bus}
                recorderBus={state.recorder.source_bus}
                deck={state.deck}
                fx={state.fx}
                onMonitorBusChange={(id) => {
                  setState((prev) => (prev ? { ...prev, monitor_bus: id } : prev));
                  api.setMonitorBus(id).catch(() => {});
                }}
                onRecorderBusChange={(id) => {
                  setState((prev) =>
                    prev ? { ...prev, recorder: { ...prev.recorder, source_bus: id } } : prev
                  );
                  api.setRecorderBus(id).catch(() => {});
                }}
                onDeckChange={handleDeckChange}
                onDeckOpenFile={handleDeckOpenFile}
                onDeckTransport={(action) => api.deckTransport(action).catch(() => {})}
                onToggleRecord={handleToggleRecord}
                onToggleFxQuick={(which) => {
                  const nextFx: FxState = {
                    reverb:
                      which === "reverb"
                        ? { ...state.fx.reverb, enabled: !state.fx.reverb.enabled }
                        : state.fx.reverb,
                    delay:
                      which === "delay"
                        ? { ...state.fx.delay, enabled: !state.fx.delay.enabled }
                        : state.fx.delay,
                    ducker:
                      which === "ducker"
                        ? { ...state.fx.ducker, enabled: !state.fx.ducker.enabled }
                        : state.fx.ducker,
                  };
                  handleFxChange(nextFx);
                }}
              />

              {/* Output Buses + Dedicated MASTER Hero Strip */}
              <div className="flex-1 min-h-0 grid grid-cols-[1fr_160px] gap-3">
                <div className="flex flex-col min-h-0 rounded-2xl bg-[#0e131f]/90 border border-slate-800/90 overflow-hidden shadow-xl ring-1 ring-white/[0.04]">
                  <div className="h-8 shrink-0 px-3 bg-[#131a29]/90 border-b border-slate-800/90 flex items-center justify-between text-[10.5px] font-bold uppercase tracking-wider">
                    <span>
                      <span className="text-violet-400">Saídas A1–A5</span>
                      <span className="text-slate-600 mx-1.5">/</span>
                      <span className="text-cyan-400">Mics B1–B3</span>
                    </span>
                    <span className="text-slate-400 text-[9.5px]">
                      {layoutMode === "studio" ? "Principais" : "Todos os 8"}
                    </span>
                  </div>

                  {/* Readable Hardware Output A1-A5 Selector Bar (Custom Dark StudioSelect!) */}
                  <div className="px-2.5 py-2 bg-[#090d16] border-b border-slate-800/80 flex items-center gap-2">
                    <Speaker size={14} className="text-violet-400 shrink-0" />
                    <div className="flex items-center gap-1 shrink-0">
                      {[0, 1, 2, 3, 4].map((idx) => (
                        <button
                          key={idx}
                          type="button"
                          onClick={() => setSelectedHwOutTab(idx)}
                          title={`Selecionar dispositivo físico para A${idx + 1}`}
                          className={`h-6 w-7 rounded-md font-mono text-[10px] font-bold border transition-all ${
                            selectedHwOutTab === idx
                              ? "bg-violet-500/25 border-violet-400 text-violet-100"
                              : state.buses[idx].device_name
                              ? "bg-slate-900 border-violet-500/35 text-violet-300/80 hover:border-violet-400"
                              : "bg-slate-900 border-slate-800 text-slate-500 hover:text-slate-300"
                          }`}
                        >
                          A{idx + 1}
                        </button>
                      ))}
                    </div>
                    <StudioSelect
                      value={activeHwBus.device_name ?? ""}
                      options={hwOutOptions}
                      placeholder={`Saída ${activeHwBus.label} desligada`}
                      accent="amber"
                      size="sm"
                      className="flex-1 min-w-0"
                      onChange={(val) =>
                        handleBusChange({ ...activeHwBus, device_name: val || null })
                      }
                    />
                  </div>

                  <div className="flex-1 min-h-0 flex gap-2 p-2 overflow-x-auto">
                    {visibleBuses.map((bus) => (
                      <MasterBusStrip
                        key={bus.id}
                        bus={bus}
                        peakL={telemetry.bus_peaks_l[bus.id] ?? 0}
                        peakR={telemetry.bus_peaks_r[bus.id] ?? 0}
                        clipped={telemetry.bus_clip[bus.id] ?? false}
                        isSofSelected={sofBusId === bus.id}
                        onSelectSof={(id) => setSofBusId((prev) => (prev === id ? null : id))}
                        onOpenEq={(id) => {
                          setEqBusId(id);
                          setActiveTab("eqfx");
                        }}
                        onChange={handleBusChange}
                      />
                    ))}
                  </div>
                </div>

                {/* Dedicated Prominent MASTER OUT Strip */}
                <MasterOutStrip
                  master={state.master}
                  peakL={telemetry.master_peak_l}
                  peakR={telemetry.master_peak_r}
                  clipped={telemetry.master_clip}
                  limiterGrDb={telemetry.master_limiter_gr_db ?? 0}
                  onChange={handleMasterChange}
                  onOpenAiStudio={() => setActiveTab("ai")}
                  onOpenEqFx={() => setActiveTab("eqfx")}
                />
              </div>
            </section>
          </div>
        )}

        {activeTab === "router" && (
          <AppRouterView
            streams={streams}
            devices={devices}
            onRefresh={refreshStreamsAndDevices}
            onMoveStream={async (idx, sink) => {
              await api.moveAppStream(idx, sink);
              await refreshStreamsAndDevices();
              notify(`App #${idx} direcionado para ${sink}`);
            }}
            onSetStreamVolume={async (idx, vol) => {
              await api.setAppStreamVolume(idx, vol);
              setStreams((prev) =>
                prev.map((s) => (s.index === idx ? { ...s, volume_pct: vol } : s))
              );
            }}
            onSetStreamMute={async (idx, mute) => {
              await api.setAppStreamMute(idx, mute);
              setStreams((prev) => prev.map((s) => (s.index === idx ? { ...s, muted: mute } : s)));
            }}
            onSetDefaultSink={async (sink) => {
              await api.setDefaultSink(sink);
              await refreshStreamsAndDevices();
              notify(`Saída padrão alterada para ${sink}`);
            }}
            onSetDefaultSource={async (src) => {
              await api.setDefaultSource(src);
              await refreshStreamsAndDevices();
              notify(`Microfone padrão alterado para ${src}`);
            }}
          />
        )}

        {activeTab === "eqfx" && (
          <EqFxRackView
            buses={state.buses}
            strips={state.strips}
            selectedBusId={eqBusId}
            fx={state.fx}
            master={state.master}
            duckerGrDb={telemetry.ducker_gr_db}
            onSelectBus={setEqBusId}
            onBusChange={handleBusChange}
            onStripChange={handleStripChange}
            onFxChange={handleFxChange}
            onMasterChange={handleMasterChange}
          />
        )}

        {activeTab === "macros" && (
          <MacrosSoundpadView
            macros={state.macros}
            soundpad={state.soundpad}
            onExecuteMacro={async (id) => {
              const next = await api.executeMacro(id);
              setState(next);
              const m = state.macros.find((x) => x.id === id);
              if (m) notify(`Macro executada: ${m.name}`);
            }}
            onSaveMacros={async (macros: MacroButton[]) => {
              const next = await api.saveMacros(macros);
              setState(next);
            }}
            onTriggerSoundpad={(slotId) => {
              api.triggerSoundpad(slotId).catch((e) => notify(`Erro no Soundpad: ${String(e)}`));
            }}
            onUpdateSoundpadSlot={async (slot: SoundpadSlot) => {
              const next = await api.updateSoundpadSlot(slot);
              setState(next);
            }}
            onPickSoundpadFile={async (slot) => {
              const path = await api.pickAudioFile();
              if (!path) return;
              const fileName = path.split("/").pop()?.replace(/\.[^.]+$/, "") ?? slot.name;
              const updated: SoundpadSlot = {
                ...slot,
                file_path: path,
                name: fileName.slice(0, 18),
              };
              const next = await api.updateSoundpadSlot(updated);
              setState(next);
              notify(`"${fileName}" carregado no Pad ${slot.id + 1}`);
            }}
          />
        )}

        {activeTab === "patchbay" && (
          <PatchbayView
            state={state}
            devices={devices}
            telemetry={telemetry}
            onRestartVirtualDevices={async () => {
              const ready = await api.restartVirtualDevices();
              await refreshStreamsAndDevices();
              notify(
                ready
                  ? "Dispositivos virtuais PipeWire reiniciados!"
                  : "Falha ao reiniciar dispositivos virtuais"
              );
            }}
            onExportJson={() => api.exportStateJson()}
            onImportJson={async (json) => {
              try {
                const next = await api.importStateJson(json);
                setState(next);
                notify("Preset JSON importado com sucesso!");
              } catch (e) {
                notify(`Erro ao importar JSON: ${String(e)}`);
              }
            }}
          />
        )}

        {activeTab === "ai" && (
          <AiStudioView
            state={state}
            telemetry={telemetry}
            onStripToggleAi={handleStripToggleAi}
            onMasterToggleAi={handleMasterToggleAi}
            onStemGainsChange={(stripId, v, d, b, o) =>
              api
                .aiSetStemGains(stripId, v, d, b, o)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onAutoMixTargetChange={(stripId, targetDb) =>
              api
                .aiSetAutoMixTarget(stripId, targetDb)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onLoudnessTargetChange={(stripId, lufs) =>
              api
                .aiSetLoudnessTarget(stripId, lufs)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onAutoEqStrengthChange={(stripId, strength) =>
              api
                .aiSetAutoEqStrength(stripId, strength)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onAdvNoiseStrengthChange={(stripId, strength) =>
              api
                .aiSetAdvNoiseStrength(stripId, strength)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onAecDepthChange={(stripId, depthDb) =>
              api
                .aiSetAecDepth(stripId, depthDb)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onMasteringChange={(presetIdx, strength) =>
              api
                .aiSetMastering(presetIdx, strength)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onMasterLoudnessChange={(lufs) =>
              api
                .aiSetMasterLoudnessTarget(lufs)
                .then((next) => setState(next))
                .catch((e) => console.error(e))
            }
            onStripRnnoiseToggle={(s) =>
              handleStripChange({ ...s, rnnoise_enabled: !s.rnnoise_enabled })
            }
          />
        )}

        {activeTab === "settings" && (
          <SettingsView
            strips={state.strips}
            buses={state.buses}
            onNotify={notify}
            applyTheme={applyTheme}
            onConfigChange={setAppConfig}
          />
        )}
      </main>

      {inspectedStrip && (
        <StripInspectorModal
          strip={inspectedStrip}
          isCalibrating={telemetry.calibrating_strip === inspectedStrip.id}
          calibrationProgress={telemetry.calibration_progress ?? 0}
          micMonitorTest={Boolean(state.master.mic_monitor_test)}
          onToggleMicMonitor={() =>
            handleMasterChange({
              ...state.master,
              mic_monitor_test: !state.master.mic_monitor_test,
            })
          }
          onStartCalibration={(sid) => {
            api
              .startMicCalibration(sid)
              .then(() => notify("Calibrando microfone… Fale normalmente por 5 segundos!"))
              .catch((e) => notify(`Erro ao calibrar: ${String(e)}`));
          }}
          onChange={handleStripChange}
          onToggleAi={handleStripToggleAi}
          onOpenAiStudio={() => setActiveTab("ai")}
          onClose={() => setInspectStripId(null)}
        />
      )}

      {toast && (
        <div className="fixed bottom-4 right-4 z-50 px-4 py-2.5 rounded-xl bg-[#151e30]/95 backdrop-blur-xl border border-violet-500/60 text-xs font-semibold text-slate-100 shadow-[0_12px_32px_rgba(0,0,0,0.6)] es-nowrap">
          {toast}
        </div>
      )}
    </div>
  );
};

export default App;
