import React, { useEffect, useId, useMemo, useRef, useState } from "react";
import { tx } from "../locale";

export interface FluentSelectOption {
  value: string;
  label: string;
  description?: string;
  disabled?: boolean;
}

export interface FluentSelectProps {
  value: string;
  options: FluentSelectOption[];
  onChange: (value: string) => void;
  className?: string;
  ariaLabel?: string;
  disabled?: boolean;
  placeholder?: string;
}

/**
 * Custom glass select. Avoids native <select> popups on Windows WebView2,
 * which can show garbled option rows when the controlled value does not match
 * any <option> or when page CSS leaks into the system dropdown.
 */
export const FluentSelect: React.FC<FluentSelectProps> = ({
  value,
  options,
  onChange,
  className = "",
  ariaLabel,
  disabled = false,
  placeholder = tx("请选择"),
}) => {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const listId = useId();

  const selected = useMemo(
    () => options.find((o) => o.value === value) ?? null,
    [options, value]
  );

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return (
    <div
      className={"fluent-select-wrap" + (open ? " open" : "") + (disabled ? " disabled" : "") + (className ? " " + className : "")}
      ref={rootRef}
    >
      <button
        type="button"
        className="fluent-select-trigger"
        aria-label={ariaLabel}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listId}
        disabled={disabled}
        onClick={() => !disabled && setOpen((v) => !v)}
      >
        <span className={"fluent-select-label" + (selected ? "" : " placeholder")}>
          {selected?.label ?? placeholder}
        </span>
        <span className="fluent-select-chevron" aria-hidden="true" />
      </button>
      {open && (
        <ul className="fluent-select-menu" role="listbox" id={listId}>
          {options.map((opt) => {
            const isSel = opt.value === value;
            return (
              <li key={opt.value} role="presentation">
                <button
                  type="button"
                  role="option"
                  aria-selected={isSel}
                  className={"fluent-select-option" + (isSel ? " selected" : "")}
                  disabled={opt.disabled}
                  onClick={() => {
                    if (opt.disabled) return;
                    onChange(opt.value);
                    setOpen(false);
                  }}
                >
                  <span className="fluent-select-option-label">{opt.label}</span>
                  {opt.description ? (
                    <span className="fluent-select-option-desc">{opt.description}</span>
                  ) : null}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
};

export default FluentSelect;
