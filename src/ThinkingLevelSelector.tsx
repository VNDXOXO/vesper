const LEVELS = [
  // { id: "", short: "auto", label: "DEFAULT", heightClass: "h-2.5" },
  { id: "MINIMAL", short: "min", label: "MINIMAL", heightClass: "h-5" },
  { id: "LOW", short: "low", label: "LOW", heightClass: "h-8" },
  { id: "MEDIUM", short: "med", label: "MEDIUM", heightClass: "h-11" },
  { id: "HIGH", short: "high", label: "HIGH", heightClass: "h-14" },
] as const;

type Props = {
  value: string;
  onChange: (level: string) => void;
};

export default function ThinkingLevelSelector({ value, onChange }: Props) {
  const normalized = value.trim().toUpperCase();
  const matchedIndex = LEVELS.findIndex((l) => l.id === normalized);
  const activeIndex = matchedIndex === -1 ? 0 : matchedIndex;
  const activeLabel = matchedIndex === -1 && normalized ? normalized : LEVELS[activeIndex].label;

  return (
    <div className="flex flex-col gap-3" role="radiogroup" aria-label="Thinking level">
      <div className="flex items-center justify-between">
        <span className="text-xs font-medium uppercase tracking-wider text-[var(--color-on-surface-variant)]">
          Thinking level
        </span>
        <span className="font-mono text-xs font-semibold tracking-wider text-[var(--color-success)]">
          {activeLabel}
        </span>
      </div>

      <div className="grid grid-cols-5 gap-2">
        {LEVELS.map((level, index) => {
          const isFilled = index <= activeIndex;
          const isSelected = index === activeIndex;

          return (
            <button
              key={level.short}
              type="button"
              role="radio"
              aria-checked={isSelected}
              onClick={() => onChange(level.id)}
              className="group flex cursor-pointer flex-col items-stretch gap-2 text-left focus:outline-none"
            >
              <span className="flex h-14 items-end">
                <span
                  className={`w-full transition-colors duration-150 ${level.heightClass} ${
                    isFilled
                      ? "bg-[var(--color-success)] group-hover:bg-[var(--color-success)]/85"
                      : "bg-[#262932] group-hover:bg-[#323642]"
                  }`}
                />
              </span>
              <span
                className={`font-mono text-xs transition-colors ${
                  isSelected
                    ? "text-[var(--color-on-surface)]"
                    : "text-[var(--color-on-surface-subtle)] group-hover:text-[var(--color-on-surface-variant)]"
                }`}
              >
                {level.short}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
