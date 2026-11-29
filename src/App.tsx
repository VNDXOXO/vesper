import { useEffect, useState } from "react";
import { getSettings, hasApiKey, saveApiKey, saveSettings, type Settings } from "./api";
import HotkeyInput from "./HotKeyInput";
import "./App.css";
import {CheckShield} from '@boxicons/react'

const MODELS = [
  { id: "gemini-3.6-flash", label: "Gemini 3.6 Flash" },
  { id: "gemini-3.5-flash-lite", label: "Gemini 3.5 Flash-Lite" },
];

const THINKING_LEVELS = [
  { id: "MINIMAL", label: "Minimal" },
  { id: "LOW", label: "Low" },
  { id: "MEDIUM", label: "Medium" },
  { id: "HIGH", label: "High" },
  { id: "", label: "Off" },
];

type Status = { kind: "ok" | "error"; text: string } | null;

export default function App() {
  const [saved, setSaved] = useState<Settings | null>(null); // what Rust has
  const [form, setForm] = useState<Settings | null>(null);   // what you're editing
  const [keySaved, setKeySaved] = useState(false);
  const [newKey, setNewKey] = useState("");
  const [status, setStatus] = useState<Status>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    Promise.all([getSettings(), hasApiKey()])
      .then(([settings, hasKey]) => {
        setSaved(settings);
        setForm(settings);
        setKeySaved(hasKey);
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

  return (
    <main className="mx-auto flex min-h-screen max-w-2xl flex-col gap-6 px-6 py-8">
      <header className="space-y-1 border-b border-[var(--color-border-subtle)] pb-4">
        <h1 className="text-2xl font-semibold tracking-tight text-[var(--color-on-surface)]">Vesper.</h1>
        <p className="text-sm text-[var(--color-on-surface-variant)]">
          Select text anywhere, press your hotkey, paste the answer.
        </p>
      </header>

      <section className={sectionClass}>
        <label className={labelClass}>Hotkey</label>
        <HotkeyInput value={form.hotkey} onChange={(h) => update("hotkey", h)} />
      </section>

      <section className={sectionClass}>
        <label htmlFor="key" className={labelClass}>Gemini API key</label>
        <input
          id="key"
          type="password"
          autoComplete="off"
          className={`${controlClass} font-mono text-[13px]`}
          placeholder={keySaved ? "Saved. Type a new key to replace it" : "Paste your API key"}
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

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <section className={sectionClass}>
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

        <section className={sectionClass}>
          <label htmlFor="thinking" className={labelClass}>Thinking level</label>
          <select
            id="thinking"
            className={controlClass}
            value={form.thinkingLevel}
            onChange={(e) => update("thinkingLevel", e.target.value)}
          >
            {THINKING_LEVELS.map((t) => (
              <option key={t.id} value={t.id}>{t.label}</option>
            ))}
          </select>
        </section>
      </div>

      <details className="group rounded-none border border-[var(--color-border-subtle)] bg-[var(--color-surface-container-low)] px-4 py-3">
        <summary className="cursor-pointer select-none text-sm font-medium text-[var(--color-on-surface-variant)] transition-colors hover:text-[var(--color-on-surface)]">
          Advanced
        </summary>
        <div className="mt-3 flex flex-col gap-4 border-t border-[var(--color-border-subtle)] pt-3">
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
          className="inline-flex cursor-pointer items-center justify-center rounded-none border border-white/10 bg-[var(--color-primary-container)] px-5 py-2.5 text-sm font-medium text-[var(--color-on-primary-container)] shadow-[var(--shadow-glow-indigo)] transition-all hover:bg-[#4f46e5] disabled:cursor-not-allowed disabled:opacity-45 disabled:shadow-none"
          disabled={!hasChanges || saving}
          onClick={onSave}
        >
          {saving ? "Saving..." : "Save"}
        </button>
      </footer>
    </main>
  );
}