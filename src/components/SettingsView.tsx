import React, { useCallback, useEffect, useState } from "react";
import {
  ChevronRight,
  Keyboard,
  Monitor,
  Palette,
  RotateCcw,
  Save,
  Settings,
  SlidersVertical,
} from "lucide-react";
import { api } from "../api/tauri";
import type { AppConfig, BusState, StripState, ThemeColors } from "../types/mixer";
import {
  DEFAULT_ENABLED_BUSES,
  DEFAULT_ENABLED_STRIPS,
  normalizeAppConfig,
  THEME_PRESETS,
} from "../types/mixer";

interface SettingsViewProps {
  strips: StripState[];
  buses: BusState[];
  onNotify: (msg: string) => void;
  /** Aplica as cores do tema nas variáveis CSS do :root (fornecido pelo App). */
  applyTheme: (colors: ThemeColors, themeId: string) => void;
  /** Sincroniza mudanças de configuração (ex. canais ativos) ao vivo com o Mixer. */
  onConfigChange: (cfg: AppConfig) => void;
}

const stripTag = (s: StripState) =>
  s.is_virtual
    ? s.id === 5
      ? "VAIO"
      : s.id === 6
      ? "AUX"
      : s.id === 7
      ? "VAIO3"
      : "GAME"
    : `IN ${s.id + 1}`;

export const SettingsView: React.FC<SettingsViewProps> = ({
  strips,
  buses,
  onNotify,
  applyTheme,
  onConfigChange,
}) => {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [presetId, setPresetId] = useState<string>("easysound-dark");
  const [custom, setCustom] = useState<ThemeColors>(THEME_PRESETS[0].colors);
  const [saving, setSaving] = useState(false);

  const themeColorsFor = useCallback((id: string): ThemeColors => {
    const found = THEME_PRESETS.find((t) => t.id === id);
    return found ? found.colors : THEME_PRESETS[0].colors;
  }, []);

  useEffect(() => {
    api
      .getAppConfig()
      .then((raw) => {
        const cfg = normalizeAppConfig(raw);
        setConfig(cfg);
        onConfigChange(cfg);
        setPresetId(cfg.theme || "easysound-dark");
        const initialCustom = cfg.custom_theme ?? themeColorsFor(cfg.theme || "easysound-dark");
        setCustom(initialCustom);
        applyTheme(
          cfg.theme === "custom" && cfg.custom_theme
            ? cfg.custom_theme
            : themeColorsFor(cfg.theme || "easysound-dark"),
          cfg.theme || "easysound-dark"
        );
      })
      .catch((e) => {
        console.error("Falha ao carregar configurações:", e);
        onNotify("Falha ao carregar configurações");
      });
  }, [applyTheme, onConfigChange, onNotify, themeColorsFor]);

  const activeColors: ThemeColors =
    presetId === "custom" ? custom : themeColorsFor(presetId);

  const handlePresetChange = useCallback(
    (id: string) => {
      setPresetId(id);
      if (id !== "custom") {
        const nextColors = themeColorsFor(id);
        setCustom(nextColors);
        applyTheme(nextColors, id);
      } else {
        applyTheme(custom, "custom");
      }
    },
    [applyTheme, custom, themeColorsFor]
  );

  const handleColorChange = useCallback(
    (key: keyof ThemeColors, value: string) => {
      setCustom((prev) => {
        const updated = { ...prev, [key]: value };
        applyTheme(updated, "custom");
        return updated;
      });
    },
    [applyTheme]
  );

  const handleSave = useCallback(async () => {
    if (!config) return;
    setSaving(true);
    try {
      const next: AppConfig = {
        ...config,
        theme: presetId,
        custom_theme: presetId === "custom" ? custom : null,
      };
      const warnings = await api.saveAppConfig(next);
      setConfig(next);
      onConfigChange(next);
      applyTheme(activeColors, presetId);
      if (warnings && warnings.length > 0) {
        onNotify(`Configurações salvas (aviso de atalhos: ${warnings[0]})`);
      } else {
        onNotify("Configurações, canais e atalhos salvos com sucesso!");
      }
    } catch (e) {
      onNotify(`Falha ao salvar: ${String(e)}`);
    } finally {
      setSaving(false);
    }
  }, [config, presetId, custom, activeColors, applyTheme, onConfigChange, onNotify]);

  const updateChannelConfig = useCallback(
    (updater: (prev: AppConfig) => AppConfig) => {
      setConfig((prev) => {
        if (!prev) return prev;
        const next = updater(prev);
        onConfigChange(next);
        // Salva automaticamente a visibilidade de canais para efeito imediato e persistente
        api.saveAppConfig(next).catch(() => {});
        return next;
      });
    },
    [onConfigChange]
  );

  const toggleStripChannel = useCallback(
    (stripId: number) => {
      updateChannelConfig((prev) => {
        const arr = [...(prev.enabled_strips ?? DEFAULT_ENABLED_STRIPS)];
        const current = Boolean(arr[stripId]);
        // Mantém sempre pelo menos 1 canal de entrada ativo
        if (current && arr.filter(Boolean).length <= 1) {
          onNotify("Mantenha pelo menos 1 canal de entrada ativo");
          return prev;
        }
        arr[stripId] = !current;
        return { ...prev, enabled_strips: arr };
      });
    },
    [onNotify, updateChannelConfig]
  );

  const toggleBusChannel = useCallback(
    (busId: number) => {
      updateChannelConfig((prev) => {
        const arr = [...(prev.enabled_buses ?? DEFAULT_ENABLED_BUSES)];
        const current = Boolean(arr[busId]);
        // Mantém sempre pelo menos 1 barramento de saída ativo
        if (current && arr.filter(Boolean).length <= 1) {
          onNotify("Mantenha pelo menos 1 barramento de saída ativo");
          return prev;
        }
        arr[busId] = !current;
        return { ...prev, enabled_buses: arr };
      });
    },
    [onNotify, updateChannelConfig]
  );

  const handleResetDefaults = useCallback(() => {
    const defColors = THEME_PRESETS[0].colors;
    setConfig((prev) => {
      if (!prev) return prev;
      const next: AppConfig = {
        ...prev,
        start_in_tray: false,
        minimize_to_tray: true,
        theme: "easysound-dark",
        custom_theme: null,
        global_hotkeys_enabled: true,
        cough_shortcut: "Ctrl+Shift+M",
        mic_mute_shortcut: "Ctrl+Shift+F1",
        master_mute_shortcut: "Ctrl+Shift+F2",
        enabled_strips: [...DEFAULT_ENABLED_STRIPS],
        enabled_buses: [...DEFAULT_ENABLED_BUSES],
      };
      onConfigChange(next);
      return next;
    });
    setPresetId("easysound-dark");
    setCustom(defColors);
    applyTheme(defColors, "easysound-dark");
    onNotify("Padrões restaurados — clique em Salvar para persistir");
  }, [applyTheme, onConfigChange, onNotify]);

  if (!config) {
    return (
      <div className="flex-1 min-h-0 flex flex-col items-center justify-center p-6">
        <div className="w-10 h-10 rounded-full bg-violet-500/20 flex items-center justify-center text-violet-400 mb-3">
          <Settings size={22} />
        </div>
        <h2 className="text-sm font-semibold text-slate-100 mb-1">
          Carregando configurações…
        </h2>
      </div>
    );
  }

  const toggleRow = (
    id: string,
    label: string,
    desc: string,
    value: boolean,
    onToggle: (checked: boolean) => void,
    icon: React.ReactNode
  ) => (
    <div
      key={id}
      onClick={() => onToggle(!value)}
      className="flex items-center justify-between gap-3 px-4 py-3 rounded-xl border border-slate-800/80 bg-[#0a0e16]/70 hover:border-slate-700 cursor-pointer transition-colors"
    >
      <div className="flex items-center gap-3 min-w-0">
        <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/40 flex items-center justify-center text-violet-300 shrink-0">
          {icon}
        </div>
        <div className="min-w-0">
          <div className="text-xs font-semibold text-slate-200">{label}</div>
          <div className="text-[10.5px] text-slate-400">{desc}</div>
        </div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={value}
        aria-label={label}
        onClick={(e) => {
          e.stopPropagation();
          onToggle(!value);
        }}
        className={`relative inline-flex items-center h-6 w-11 p-0.5 shrink-0 cursor-pointer rounded-full border transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-violet-500/60 ${
          value
            ? "bg-violet-600 border-violet-400"
            : "bg-slate-800 border-slate-700"
        }`}
      >
        <span
          className={`block h-4 w-4 rounded-full bg-white shadow transition-transform ${
            value ? "translate-x-5" : "translate-x-0.5"
          }`}
        />
      </button>
    </div>
  );

  return (
    <div className="flex-1 min-h-0 overflow-y-auto p-6">
      <div className="max-w-4xl mx-auto flex flex-col gap-5">
        {/* Header */}
        <div className="flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-xl bg-violet-500/20 border border-violet-500/40 flex items-center justify-center text-violet-400">
              <Settings size={20} />
            </div>
            <div>
              <h2 className="text-sm font-bold text-slate-100">
                Configurações do EasySound Pro
              </h2>
              <p className="text-[11px] text-slate-400">
                Bandeja do sistema, atalhos globais e tema visual — Versão 1.3.0
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={handleResetDefaults}
            className="h-8 px-3 rounded-lg bg-slate-900/90 hover:bg-slate-800 border border-slate-700 text-xs font-semibold text-slate-300 flex items-center gap-1.5 transition-colors"
          >
            <RotateCcw size={13} /> Restaurar Padrões
          </button>
        </div>

        {/* Canais Ativos no Mixer (Entradas e Saídas) */}
        <section className="rounded-2xl border border-slate-800/90 bg-[#0e131f]/85 p-4 shadow-lg ring-1 ring-white/[0.03] flex flex-col gap-3.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <SlidersVertical size={16} className="text-cyan-400 shrink-0" />
              <h3 className="text-xs font-bold text-slate-200 uppercase tracking-wider">
                Canais Ativos no Mixer (Entradas &amp; Saídas)
              </h3>
            </div>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() =>
                  updateChannelConfig((prev) => ({
                    ...prev,
                    enabled_strips: [true, false, false, false, false, true, true, false, true],
                    enabled_buses: [true, false, false, false, false, true, true, false],
                  }))
                }
                className="h-6 px-2.5 rounded-md bg-slate-900 hover:bg-slate-800 border border-slate-700 text-[10px] font-semibold text-slate-300"
              >
                Mínimo (Mic/PC/Discord/Game)
              </button>
              <button
                type="button"
                onClick={() =>
                  updateChannelConfig((prev) => ({
                    ...prev,
                    enabled_strips: [...DEFAULT_ENABLED_STRIPS],
                    enabled_buses: [...DEFAULT_ENABLED_BUSES],
                  }))
                }
                className="h-6 px-2.5 rounded-md bg-violet-500/15 hover:bg-violet-500/25 border border-violet-500/40 text-[10px] font-semibold text-violet-200"
              >
                Padrão Studio
              </button>
              <button
                type="button"
                onClick={() =>
                  updateChannelConfig((prev) => ({
                    ...prev,
                    enabled_strips: new Array(9).fill(true),
                    enabled_buses: new Array(8).fill(true),
                  }))
                }
                className="h-6 px-2.5 rounded-md bg-cyan-500/15 hover:bg-cyan-500/25 border border-cyan-500/40 text-[10px] font-semibold text-cyan-200"
              >
                Ativar Todos (9×8)
              </button>
            </div>
          </div>

          <p className="text-[11px] text-slate-400">
            Ative ou desative quais canais aparecem no <strong>Modo Studio</strong> do Mixer. As mudanças são aplicadas e salvas instantaneamente.
          </p>

          <div className="flex flex-col gap-2">
            <span className="text-[10px] font-bold uppercase tracking-wider text-violet-300">
              Entradas Físicas (IN 1–IN 5) e Virtuais (VAIO / AUX / VAIO3 / GAME)
            </span>
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2">
              {strips.map((s) => {
                const enabled = Boolean((config.enabled_strips ?? DEFAULT_ENABLED_STRIPS)[s.id]);
                return (
                  <div
                    key={s.id}
                    onClick={() => toggleStripChannel(s.id)}
                    className={`flex items-center justify-between gap-2 px-3 py-2 rounded-xl border cursor-pointer transition-all ${
                      enabled
                        ? s.is_virtual
                          ? "bg-cyan-500/10 border-cyan-500/40"
                          : "bg-violet-500/10 border-violet-500/40"
                        : "bg-[#0a0e16]/60 border-slate-800/80 opacity-65 hover:opacity-100"
                    }`}
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className={`px-1.5 py-0.5 rounded font-mono text-[9.5px] font-bold border shrink-0 ${
                          s.is_virtual
                            ? "bg-cyan-500/15 border-cyan-500/40 text-cyan-300"
                            : "bg-violet-500/15 border-violet-500/40 text-violet-300"
                        }`}
                      >
                        {stripTag(s)}
                      </span>
                      <span className="text-xs font-semibold text-slate-200 truncate">
                        {s.name}
                      </span>
                    </div>
                    <button
                      type="button"
                      role="switch"
                      aria-checked={enabled}
                      aria-label={`Ativar ${s.name}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        toggleStripChannel(s.id);
                      }}
                      className={`relative inline-flex items-center h-5 w-9 p-0.5 shrink-0 cursor-pointer rounded-full border transition-colors ${
                        enabled
                          ? s.is_virtual
                            ? "bg-cyan-600 border-cyan-400"
                            : "bg-violet-600 border-violet-400"
                          : "bg-slate-800 border-slate-700"
                      }`}
                    >
                      <span
                        className={`block h-3.5 w-3.5 rounded-full bg-white shadow transition-transform ${
                          enabled ? "translate-x-4" : "translate-x-0.5"
                        }`}
                      />
                    </button>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="flex flex-col gap-2 pt-1">
            <span className="text-[10px] font-bold uppercase tracking-wider text-cyan-300">
              Barramentos de Saída (A1–A5 Físicos e B1–B3 Mics Virtuais)
            </span>
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2">
              {buses.map((b) => {
                const enabled = Boolean((config.enabled_buses ?? DEFAULT_ENABLED_BUSES)[b.id]);
                return (
                  <div
                    key={b.id}
                    onClick={() => toggleBusChannel(b.id)}
                    className={`flex items-center justify-between gap-2 px-3 py-2 rounded-xl border cursor-pointer transition-all ${
                      enabled
                        ? b.is_virtual
                          ? "bg-cyan-500/10 border-cyan-500/40"
                          : "bg-violet-500/10 border-violet-500/40"
                        : "bg-[#0a0e16]/60 border-slate-800/80 opacity-65 hover:opacity-100"
                    }`}
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className={`px-1.5 py-0.5 rounded font-mono text-[9.5px] font-bold border shrink-0 ${
                          b.is_virtual
                            ? "bg-cyan-500/15 border-cyan-500/40 text-cyan-300"
                            : "bg-violet-500/15 border-violet-500/40 text-violet-300"
                        }`}
                      >
                        {b.label}
                      </span>
                      <span className="text-xs font-semibold text-slate-200 truncate">
                        {b.name}
                      </span>
                    </div>
                    <button
                      type="button"
                      role="switch"
                      aria-checked={enabled}
                      aria-label={`Ativar ${b.label}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        toggleBusChannel(b.id);
                      }}
                      className={`relative inline-flex items-center h-5 w-9 p-0.5 shrink-0 cursor-pointer rounded-full border transition-colors ${
                        enabled
                          ? b.is_virtual
                            ? "bg-cyan-600 border-cyan-400"
                            : "bg-violet-600 border-violet-400"
                          : "bg-slate-800 border-slate-700"
                      }`}
                    >
                      <span
                        className={`block h-3.5 w-3.5 rounded-full bg-white shadow transition-transform ${
                          enabled ? "translate-x-4" : "translate-x-0.5"
                        }`}
                      />
                    </button>
                  </div>
                );
              })}
            </div>
          </div>
        </section>

        {/* Bandeja do sistema */}
        <section className="rounded-2xl border border-slate-800/90 bg-[#0e131f]/85 p-4 shadow-lg ring-1 ring-white/[0.03] flex flex-col gap-3">
          <div className="flex items-center gap-2">
            <Monitor size={16} className="text-cyan-400 shrink-0" />
            <h3 className="text-xs font-bold text-slate-200 uppercase tracking-wider">
              Bandeja do Sistema (Systray)
            </h3>
          </div>
          <p className="text-[11px] text-slate-400">
            O EasySound Pro permanece acessível pelo ícone da bandeja mesmo com
            a janela principal escondida. Compatível com Linux (AppIndicator),
            Windows e macOS.
          </p>
          <div className="flex flex-col gap-2.5">
            {toggleRow(
              "start-in-tray",
              "Iniciar EasySound na bandeja",
              "A janela principal começa escondida; o app fica apenas no ícone da bandeja ao iniciar.",
              config.start_in_tray,
              (v) => setConfig((prev) => (prev ? { ...prev, start_in_tray: v } : prev)),
              <Monitor size={16} />
            )}
            {toggleRow(
              "minimize-to-tray",
              "Minimizar para bandeja ao fechar",
              'Clicar em "X" esconde a janela para a bandeja em vez de encerrar o app.',
              config.minimize_to_tray,
              (v) => setConfig((prev) => (prev ? { ...prev, minimize_to_tray: v } : prev)),
              <ChevronRight size={16} />
            )}
          </div>
        </section>

        {/* Atalhos Globais & Botão Tosse */}
        <section className="rounded-2xl border border-slate-800/90 bg-[#0e131f]/85 p-4 shadow-lg ring-1 ring-white/[0.03] flex flex-col gap-3">
          <div className="flex items-center gap-2">
            <Keyboard size={16} className="text-violet-400 shrink-0" />
            <h3 className="text-xs font-bold text-slate-200 uppercase tracking-wider">
              Atalhos Globais do Sistema &amp; Botão Tosse (Push-to-Mute)
            </h3>
          </div>
          <p className="text-[11px] text-slate-400">
            Funcionam mesmo com o EasySound minimizado ou dentro de jogos/OBS. Use combinações como{" "}
            <span className="font-mono text-slate-200">Ctrl+Shift+M</span> ou{" "}
            <span className="font-mono text-slate-200">Alt+Shift+F1</span>.
          </p>

          {toggleRow(
            "global-hotkeys",
            "Ativar Atalhos Globais do Sistema",
            "Permite controlar Botão Tosse, Mute do Mic e Mute do Master de fora da janela.",
            config.global_hotkeys_enabled,
            (v) => setConfig((prev) => (prev ? { ...prev, global_hotkeys_enabled: v } : prev)),
            <Keyboard size={16} />
          )}

          {config.global_hotkeys_enabled && (
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-1">
              <div className="flex flex-col gap-1">
                <label className="text-[10.5px] font-semibold text-slate-300">
                  Botão Tosse (Segurar p/ Mutar)
                </label>
                <input
                  type="text"
                  value={config.cough_shortcut}
                  onChange={(e) =>
                    setConfig((prev) => (prev ? { ...prev, cough_shortcut: e.target.value } : prev))
                  }
                  placeholder="Ctrl+Shift+M"
                  className="bg-[#090d16] border border-slate-700 rounded-lg px-2.5 py-1.5 font-mono text-xs text-cyan-200 focus:ring-1 focus:ring-violet-500 outline-none"
                />
              </div>
              <div className="flex flex-col gap-1">
                <label className="text-[10.5px] font-semibold text-slate-300">
                  Alternar Mute Mic (IN 1)
                </label>
                <input
                  type="text"
                  value={config.mic_mute_shortcut}
                  onChange={(e) =>
                    setConfig((prev) => (prev ? { ...prev, mic_mute_shortcut: e.target.value } : prev))
                  }
                  placeholder="Ctrl+Shift+F1"
                  className="bg-[#090d16] border border-slate-700 rounded-lg px-2.5 py-1.5 font-mono text-xs text-violet-200 focus:ring-1 focus:ring-violet-500 outline-none"
                />
              </div>
              <div className="flex flex-col gap-1">
                <label className="text-[10.5px] font-semibold text-slate-300">
                  Alternar Mute MASTER
                </label>
                <input
                  type="text"
                  value={config.master_mute_shortcut}
                  onChange={(e) =>
                    setConfig((prev) => (prev ? { ...prev, master_mute_shortcut: e.target.value } : prev))
                  }
                  placeholder="Ctrl+Shift+F2"
                  className="bg-[#090d16] border border-slate-700 rounded-lg px-2.5 py-1.5 font-mono text-xs text-rose-200 focus:ring-1 focus:ring-violet-500 outline-none"
                />
              </div>
            </div>
          )}
        </section>

        {/* Tema */}
        <section className="rounded-2xl border border-slate-800/90 bg-[#0e131f]/85 p-4 shadow-lg ring-1 ring-white/[0.03]">
          <div className="flex items-center gap-2 mb-2">
            <Palette size={16} className="text-violet-400 shrink-0" />
            <h3 className="text-xs font-bold text-slate-200 uppercase tracking-wider">
              Tema Visual
            </h3>
          </div>
          <p className="text-[11px] text-slate-400 mb-4">
            Escolha uma paleta pré-definida ou personalize as cores (a pré-visualização é aplicada em tempo real).
          </p>

          {/* Pré-definidos */}
          <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-2.5 mb-4">
            {THEME_PRESETS.map((t) => {
              const active = presetId === t.id;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => handlePresetChange(t.id)}
                  className={`es-allow-overflow flex flex-col items-center gap-2 p-3 rounded-xl border transition-all ${
                    active
                      ? "bg-violet-500/20 border-violet-400/70 shadow-[0_0_15px_rgba(124,58,237,0.25)]"
                      : "bg-[#0a0e16]/60 border-slate-800/70 hover:border-slate-600/70"
                  }`}
                >
                  <div className="flex items-center gap-1">
                    <div
                      className="w-6 h-6 rounded-md border border-white/15 shadow-sm"
                      style={{ backgroundColor: t.colors.bg_surface }}
                    />
                    <div
                      className="w-6 h-6 rounded-md border border-white/15 shadow-sm"
                      style={{ backgroundColor: t.colors.accent }}
                    />
                  </div>
                  <span className="text-[10.5px] font-semibold text-center leading-tight">
                    {active ? (
                      <span className="text-violet-200">{t.label}</span>
                    ) : (
                      <span className="text-slate-300">{t.label}</span>
                    )}
                  </span>
                </button>
              );
            })}
          </div>

          {/* Customização de cores */}
          {presetId === "custom" && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-4 border-t border-slate-800/60">
              {(
                [
                  { key: "accent", label: "Cor de destaque", color: custom.accent },
                  { key: "accent_hover", label: "Destaque secundário", color: custom.accent_hover },
                  { key: "bg_surface", label: "Fundo da superfície", color: custom.bg_surface },
                  { key: "bg_panel", label: "Fundo dos painéis", color: custom.bg_panel },
                  { key: "bg_panel_strong", label: "Fundo forte dos painéis", color: custom.bg_panel_strong },
                  { key: "text", label: "Texto principal", color: custom.text },
                  { key: "text_dim", label: "Texto secundário", color: custom.text_dim },
                  { key: "border", label: "Borda dos painéis", color: custom.border },
                ] as { key: keyof ThemeColors; label: string; color: string }[]
              ).map((field) => (
                <div key={field.key} className="flex flex-col gap-1.5">
                  <label className="flex items-center justify-between text-[11px] font-semibold text-slate-300">
                    <span>{field.label}</span>
                    <span className="font-mono text-[10px] text-slate-500">{field.color}</span>
                  </label>
                  <div className="flex items-center gap-2">
                    <input
                      type="color"
                      value={
                        /^#[0-9a-fA-F]{6}$/.test(field.color)
                          ? field.color
                          : "#7C3AED"
                      }
                      onChange={(e) => handleColorChange(field.key, e.target.value)}
                      className="h-8 w-10 rounded-lg border-0 bg-transparent cursor-pointer shrink-0"
                    />
                    <input
                      type="text"
                      value={field.color}
                      onChange={(e) => handleColorChange(field.key, e.target.value)}
                      className="flex-1 min-w-0 bg-[#090d16] border border-slate-700 rounded-lg px-2.5 py-1.5 font-mono text-[11px] text-slate-200 focus:ring-1 focus:ring-violet-500 outline-none"
                    />
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>

        {/* Ação */}
        <div className="flex justify-end">
          <button
            type="button"
            onClick={handleSave}
            disabled={saving}
            className="inline-flex items-center gap-2 px-5 py-2.5 rounded-xl bg-gradient-to-b from-violet-500/30 to-violet-600/20 border border-violet-400/60 text-violet-100 text-xs font-bold hover:from-violet-500/40 hover:to-violet-600/30 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-lg"
          >
            <Save size={14} className={saving ? "animate-spin" : ""} />
            {saving ? "Salvando…" : "Salvar Configurações"}
          </button>
        </div>
      </div>
    </div>
  );
};
