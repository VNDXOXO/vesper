import { useEffect, useState } from "react";
import { deleteApiKey, getAutostart, getMaskedApi, getSettings, hasApiKey, saveApiKey, saveSettings, setAutostart, type Settings } from "./api";
import HotkeyInput from "./HotKeyInput";
import ThinkingLevelSelector from "./ThinkingLevelSelector";
import "./App.css";
import {CheckShield,Terminal} from '@boxicons/react';

const MODELS = [
  { id: "gemini-3.6-flash", label: "Gemini 3.6 Flash" },
  { id: "gemini-3.5-flash-lite", label: "Gemini 3.5 Flash-Lite" },
];

type Status = { kind: "ok" | "error"; text: string } | null;

export default function App() {
  const [saved, setSaved] = useState<Settings | null>(null); // what Rust has
  const [form, setForm] = useState<Settings | null>(null);   // what you're editing
  const [keySaved, setKeySaved] = useState(false);
  const [maskedKey, setMaskedKey] = useState("");
  const [newKey, setNewKey] = useState("");
  const [status, setStatus] = useState<Status>(null);
  const [saving, setSaving] = useState(false);
  const [autostart, setAutostartState] = useState(false);

  useEffect(() => {
    Promise.all([getSettings(), hasApiKey(), getMaskedApi(),getAutostart()])
      .then(([settings, hasKey, masked,startsWithWindows]) => {
        setSaved(settings);
        setForm(settings);
        setKeySaved(hasKey);
        setMaskedKey(masked);
        setAutostartState(startsWithWindows);
      })
      .catch((e) => setStatus({ kind: "error", text: String(e) }));
  }, []);

  if (!form || !saved) {
    return (
      <main className="mx-auto flex min-h-screen max-w-2xl items-center justify-center px-6 py-8">
        {status ? (
          <p className="rounded-none border border-[var(--color-error)]/30 bg-[var(--color-error-container)]/40 px-4 py-3 text-sm text-[var(--color-error)]">
            {status.text}
          </p>
        ) : (
          <p className="text-sm text-[var(--color-on-surface-subtle)]">Loading...</p>
        )}
      </main>
    );
  }

  const sectionClass = "flex flex-col gap-1.5";
  const labelClass = "text-xs font-medium uppercase tracking-wider text-[var(--color-on-surface-variant)]";
  const controlClass =
    "w-full rounded-none border border-[var(--color-border-subtle)] bg-[var(--color-surface-container-lowest)] px-3.5 py-2.5 text-sm text-[var(--color-on-surface)] placeholder:text-[var(--color-on-surface-subtle)] transition-colors focus:border-[var(--color-primary-container)] focus:outline-none focus:ring-1 focus:ring-[var(--color-primary-container)]";

  function update<K extends keyof Settings>(key: K, value: Settings[K]) {
    setForm((f) => (f ? { ...f, [key]: value } : f));
    setStatus(null);
  }

  const hasChanges = JSON.stringify(form) !== JSON.stringify(saved) || newKey.trim() !== "";
  const isCustomModel = !MODELS.some((m) => m.id === form.model);
  
    // Applies right away. It isn't part of settings.json, so no Save needed.
  async function onToggleAutostart(enabled: boolean) {
    setStatus(null);
    try {
      await setAutostart(enabled);
      setAutostartState(enabled);
      setStatus({ kind: "ok", text: enabled ? "Will start with Windows." : "Won't start with Windows." });
    } catch (e) {
      setStatus({ kind: "error", text: String(e) });
    }
  }

  async function onSave() {
    if (!form) return;
    setSaving(true);
    setStatus(null);
    try {
      await saveSettings(form); // Rust validates; a bad value rejects with a message
      if (newKey.trim()) {
        await saveApiKey(newKey);
        setNewKey("");
        setKeySaved(true);
        setMaskedKey(await getMaskedApi());
      }
      const fresh = await getSettings(); // re-read the cleaned-up values
      setSaved(fresh);
      setForm(fresh);
      setStatus({ kind: "ok", text: "Saved. Changes are active now." });
    } catch (e) {
      setStatus({ kind: "error", text: String(e) });
    } finally {
      setSaving(false);
    }
  }

  async function onDeleteApiKey() {
    setSaving(true);
    setStatus(null);
    try {
      await deleteApiKey();
      setKeySaved(false);
      setMaskedKey("");
      setNewKey("");
      setStatus({ kind: "ok", text: "API key removed." });
    } catch (e) {
      setStatus({ kind: "error", text: String(e) });
    } finally {
      setSaving(false);
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-6 px-6 py-8">
      <header className="space-y-1 pb-2">
        <span className="tracking-wider text-[var(--color-success)]">// settings</span>
        <h1 className="text-5xl font-semibold tracking-tight text-[var(--color-on-surface)]">Vesper<span className="text-[var(--color-success)]">.</span></h1>
        <p className="text-sm text-[var(--color-on-surface-variant)]">
          Select text anywhere, press your hotkey, paste the answer.
        </p>
      </header>
      <div className="grid grid-cols-2 gap-2">
        <section className={`${sectionClass} bg-[var(--color-surface-container-low)] p-5 border border-[var(--color-border-subtle)]`}>
        <label className={labelClass}>Hotkey</label>
        <HotkeyInput
          value={form.hotkey}
          fallbackValue={saved.hotkey}
          onChange={(h) => update("hotkey", h)}
        />
        </section>
        <section className={`${sectionClass} bg-[var(--color-surface-container-low)] p-5 border border-[var(--color-border-subtle)]`}>
          <div className="flex items-center justify-between gap-2">
            <label htmlFor="key" className={labelClass}>Gemini API key</label>
            {keySaved && (
              <button
                type="button"
                disabled={saving}
                onClick={onDeleteApiKey}
                className="cursor-pointer font-mono text-[11px] uppercase tracking-wider text-[var(--color-error)]/80 transition-colors hover:text-[var(--color-error)] disabled:cursor-not-allowed disabled:opacity-50"
              >
                Remove
              </button>
            )}
          </div>
          <input
            id="key"
            type="password"
            autoComplete="off"
            className={`${controlClass} font-mono text-[13px]`}
            placeholder={
              keySaved
                ? maskedKey || "Saved. Type a new key to replace it"
                : "Paste your API key"
            }
            value={newKey}
            onChange={(e) => {
              setNewKey(e.target.value);
              setStatus(null);
            }}
          />
          <span className="text-xs text-[var(--color-on-surface-subtle)] flex gap-1">
            {keySaved ? <><CheckShield className="w-4 h-4 shrink-0 relative -top-[1px]"/>Stored securely in Windows Credential Manager.</> : "Get one at aistudio.google.com/apikey"}
          </span>
        </section>
        
        
          
        <section className={`${sectionClass} bg-[var(--color-surface-container-low)] p-5 border border-[var(--color-border-subtle)]`}>
          <label htmlFor="model" className={labelClass}>Model</label>
          <select
            id="model"
            className={controlClass}
            value={isCustomModel ? "custom" : form.model}
            onChange={(e) => update("model", e.target.value === "custom" ? "" : e.target.value)}
          >
            {MODELS.map((m) => (
              <option key={m.id} value={m.id}>{m.label}</option>
            ))}
            <option value="custom">Other...</option>
          </select>
          {isCustomModel && (
            <input
              className={`${controlClass} mt-1.5 font-mono text-[13px]`}
              placeholder="Model ID, e.g. gemini-3.6-flash"
              value={form.model}
              onChange={(e) => update("model", e.target.value)}
            />
          )}
        </section>

        <section className={`${sectionClass} bg-[var(--color-surface-container-low)] p-5 border border-[var(--color-border-subtle)]`}>
          <ThinkingLevelSelector
            value={form.thinkingLevel}
            onChange={(level) => update("thinkingLevel", level)}
          />
        </section>
        <section className="flex items-center justify-between gap-4 border border-[var(--color-border-subtle)] bg-[var(--color-surface-container-low)] p-5">
          <div className="flex flex-col gap-1">
            <span className={labelClass}>Launch at startup</span>
            {/* <span className="font-mono text-xs text-[var(--color-on-surface-subtle)]">
              {autostart ? "ENABLED" : "DISABLED"}
            </span> */}
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={autostart}
            aria-label="Launch at startup"
            onClick={() => onToggleAutostart(!autostart)}
            className={`relative inline-flex h-7 w-13 shrink-0 cursor-pointer items-center rounded-none border p-1 transition-colors focus:outline-none focus:ring-1 focus:ring-[var(--color-primary-container)] ${
              autostart
                ? "border-[var(--color-quaternary)]/60 bg-[var(--color-quaternary)]/20"
                : "border-[var(--color-border-glass)] bg-[var(--color-surface-container-lowest)] hover:border-[var(--color-outline)]/50"
            }`}
          >
            <span
              className={`h-4 w-4 rounded-none transition-transform duration-150 ${
                autostart
                  ? "translate-x-6 bg-[var(--color-quaternary)]"
                  : "translate-x-0 bg-[var(--color-on-surface-subtle)]"
              }`}
            />
          </button>
        </section>
        <details className="group col-span-2 rounded-none border border-[var(--color-border-subtle)] bg-[var(--color-surface-container-low)] px-4 py-3">
          <summary className="flex cursor-pointer list-none items-center gap-2 select-none text-sm font-medium text-[var(--color-on-surface-variant)] transition-colors hover:text-[var(--color-on-surface)] [&::-webkit-details-marker]:hidden">
            <Terminal className="h-4 w-4 shrink-0" />
            Advanced
          </summary>
          <div className="mt-3 flex flex-col gap-4 border-[var(--color-border-subtle)] pt-3">
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
              <section className={sectionClass}>
                <label htmlFor="tokens" className={labelClass}>Max answer tokens</label>
                <input
                  id="tokens"
                  type="number"
                  min={1}
                  className={controlClass}
                  value={form.maxOutputTokens}
                  onChange={(e) => update("maxOutputTokens", Number(e.target.value))}
                />
              </section>
              <section className={sectionClass}>
                <label htmlFor="chars" className={labelClass}>Max selection length</label>
                <input
                  id="chars"
                  type="number"
                  min={1}
                  className={controlClass}
                  value={form.maxInputChars}
                  onChange={(e) => update("maxInputChars", Number(e.target.value))}
                />
              </section>
              <section className={sectionClass}>
                <label htmlFor="timeout" className={labelClass}>Timeout (seconds)</label>
                <input
                  id="timeout"
                  type="number"
                  min={1}
                  className={controlClass}
                  value={form.timeoutSecs}
                  onChange={(e) => update("timeoutSecs", Number(e.target.value))}
                />
              </section>
            </div>

            <section className={sectionClass}>
              <label htmlFor="prompt" className={labelClass}>Instructions for the model</label>
              <textarea
                id="prompt"
                rows={5}
                className={`${controlClass} resize-y leading-relaxed`}
                value={form.systemPrompt}
                onChange={(e) => update("systemPrompt", e.target.value)}
              />
            </section>
          </div>
        </details>
      </div>

      <footer className="mt-auto flex items-center justify-between gap-4 border-t border-[var(--color-border-subtle)] pt-4">
        <div className="min-h-6">
          {status && (
            <p
              className={`inline-flex items-center rounded-none border px-3 py-1 text-xs font-medium ${
                status.kind === "ok"
                  ? "border-[var(--color-success)]/30 bg-[var(--color-success-container)]/40 text-[var(--color-success)]"
                  : "border-[var(--color-error)]/30 bg-[var(--color-error-container)]/40 text-[var(--color-error)]"
              }`}
            >
              {status.text}
            </p>
          )}
        </div>
        <button
          type="button"
          className="inline-flex cursor-pointer items-center justify-center rounded-none border border-[var(--color-primary-container)] bg-[var(--color-primary-container)] px-6 py-2.5 text-xs font-bold uppercase tracking-wider text-[var(--color-surface)] transition-all hover:border-[#818cf8] hover:bg-[#818cf8] focus:outline-none focus:ring-1 focus:ring-[#818cf8] disabled:translate-y-0 disabled:cursor-not-allowed disabled:border-[var(--color-border-glass)] disabled:bg-[var(--color-surface-container-high)] disabled:text-[var(--color-on-surface-subtle)]"
          disabled={!hasChanges || saving}
          onClick={onSave}
        >
          {saving ? "Saving..." : "Save"}
        </button>
      </footer>
    </main>
  );
}