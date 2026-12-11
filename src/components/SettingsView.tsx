import React, { useCallback, useEffect, useState } from "react";
import {
  ChevronRight,
  Monitor,
  Palette,
  RotateCcw,
  Save,
  Settings,
} from "lucide-react";
import { api } from "../api/tauri";
import type { AppConfig, ThemeColors } from "../types/mixer";
import { THEME_PRESETS } from "../types/mixer";

interface SettingsViewProps {
  onNotify: (msg: string) => void;
  /** Aplica as cores do tema nas variáveis CSS do :root (fornecido pelo App). */
  applyTheme: (colors: ThemeColors, themeId: string) => void;
}

export const SettingsView: React.FC<SettingsViewProps> = ({
  onNotify,
  applyTheme,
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
      .then((cfg) => {
        setConfig(cfg);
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
  }, [applyTheme, onNotify, themeColorsFor]);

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
      await api.saveAppConfig(next);
      setConfig(next);
      applyTheme(activeColors, presetId);
      onNotify("Configurações salvas com sucesso!");
    } catch (e) {
      onNotify(`Falha ao salvar: ${String(e)}`);
    } finally {
      setSaving(false);
    }
  }, [config, presetId, custom, activeColors, applyTheme, onNotify]);

  const handleResetDefaults = useCallback(() => {
    const defColors = THEME_PRESETS[0].colors;
    setConfig((prev) =>
      prev
        ? {
            ...prev,
            start_in_tray: false,
            minimize_to_tray: true,
            theme: "easysound-dark",
            custom_theme: null,
          }
        : prev
    );
    setPresetId("easysound-dark");
    setCustom(defColors);
    applyTheme(defColors, "easysound-dark");
    onNotify("Padrões restaurados — clique em Salvar para persistir");
  }, [applyTheme, onNotify]);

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
                Bandeja do sistema, inicialização e tema visual — Versão 1.2.0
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
