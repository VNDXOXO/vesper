import { useState, type KeyboardEvent } from "react";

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

// "ctrl+alt+space" -> "Ctrl + Alt + Space"
export function formatHotkey(hotkey: string): string {
  return hotkey
    .split("+")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" + ");
}

type Props = { value: string; onChange: (hotkey: string) => void };

export default function HotkeyInput({ value, onChange }: Props) {
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState("");

  function start() {
    setRecording(true);
    setHint("Press the new key combination (Esc to cancel)");
  }

  function stop() {
    setRecording(false);
    setHint("");
  }

  function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
    if (!recording) return;
    e.preventDefault();

    if (e.code === "Escape") return stop();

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

  return (
    <div className="hotkey">
      <input
        readOnly
        className={recording ? "hotkey-input recording" : "hotkey-input"}
        value={recording ? "Recording..." : formatHotkey(value)}
        onFocus={start}
        onClick={start}
        onBlur={stop}
        onKeyDown={onKeyDown}
      />
      {hint && <span className="hint">{hint}</span>}
    </div>
  );
}