import { useEffect, useState, type KeyboardEvent } from "react";
import { setHotkeyRecording } from "./api";

const MODIFIER_CODES = [
  "ControlLeft", "ControlRight", "AltLeft", "AltRight",
  "ShiftLeft", "ShiftRight", "MetaLeft", "MetaRight",
];

// "KeyA" -> "a", "Digit1" -> "1", "Space" -> "space", "F5" -> "f5". Modifiers -> null.
function keyName(code: string): string | null {
  if (MODIFIER_CODES.includes(code)) return null;
  if (code.startsWith("Key")) return code.slice(3).toLowerCase();
  if (code.startsWith("Digit")) return code.slice(5);
  return code.toLowerCase();
}

// "ctrl+alt+space" -> ["Ctrl", "Alt", "Space"]
export function formatHotkeyParts(hotkey: string): string[] {
  return hotkey
    .split("+")
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1));
}

// "ctrl+alt+space" -> "Ctrl + Alt + Space"
export function formatHotkey(hotkey: string): string {
  return formatHotkeyParts(hotkey).join(" + ");
}

type Props = {
  value: string;
  fallbackValue?: string;
  onChange: (hotkey: string) => void;
};

export default function HotkeyInput({ value, fallbackValue, onChange }: Props) {
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState("");

  useEffect(() => {
    return () => {
      void setHotkeyRecording(false).catch(() => {});
    };
  }, []);

  function start() {
    if (recording) return;
    setRecording(true);
    setHint("Press the new key combination (Esc to cancel)");
    void setHotkeyRecording(true).catch(() => {});
  }

  function stop() {
    if (!recording) return;
    setRecording(false);
    setHint("");
    void setHotkeyRecording(false).catch(() => {});
  }

  function onKeyDown(e: KeyboardEvent<HTMLButtonElement>) {
    if (!recording) return;
    e.preventDefault();

    if (e.key === "Escape" || e.code === "Escape") {
      if (fallbackValue !== undefined && fallbackValue !== value) {
        onChange(fallbackValue);
      }
      return stop();
    }

    const mods = [
      e.ctrlKey && "ctrl",
      e.altKey && "alt",
      e.shiftKey && "shift",
      e.metaKey && "super",
    ].filter(Boolean) as string[];

    const key = keyName(e.code);
    if (!key) {
      setHint(`${formatHotkey(mods.join("+"))} + ...`); // only modifiers held so far
      return;
    }
    if (!e.ctrlKey && !e.altKey && !e.metaKey) {
      setHint("Include Ctrl or Alt in the combination");
      return;
    }

    onChange([...mods, key].join("+"));
    stop();
  }

  const keys = formatHotkeyParts(value);

  return (
    <div className="flex flex-col gap-1.5">
      <button
        type="button"
        onFocus={start}
        onClick={start}
        onBlur={stop}
        onKeyDown={onKeyDown}
        aria-label={recording ? "Recording hotkey" : `Hotkey: ${formatHotkey(value)}`}
        className={`flex min-h-[42px] w-full cursor-pointer items-center gap-1.5 rounded-none border bg-[var(--color-surface-container-lowest)] px-3.5 py-2 text-left transition-colors focus:outline-none ${
          recording
            ? "border-[var(--color-quaternary)] ring-1 ring-[var(--color-quaternary)]"
            : "border-[var(--color-border-subtle)] hover:border-[var(--color-border-glass)] focus:border-[var(--color-primary-container)] focus:ring-1 focus:ring-[var(--color-primary-container)]"
        }`}
      >
        {recording ? (
          <span className="flex items-center gap-2 font-mono text-xs text-[var(--color-quaternary)]">
            {/* <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-[var(--color-quaternary)]" /> */}
            Recording...
          </span>
        ) : (
          keys.map((part, index) => (
            <span key={`${part}-${index}`} className="inline-flex items-center gap-1.5">
              {index > 0 && (
                <span className="text-xs text-[var(--color-on-surface-subtle)]">+</span>
              )}
              <kbd className="inline-flex items-center rounded-none border border-[var(--color-border-glass)] bg-[var(--color-surface-container-high)] px-2 py-0.5 font-mono text-xs font-medium text-[var(--color-on-surface)] shadow-[inset_0_-1px_0_rgba(255,255,255,0.08)]">
                {part}
              </kbd>
            </span>
          ))
        )}
      </button>
      {hint && <span className="text-xs text-[var(--color-on-surface-subtle)]">{hint}</span>}
    </div>
  );
}