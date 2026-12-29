import React, { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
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
 * The menu is portaled to body so card stacking contexts cannot cover it.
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
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLUListElement>(null);
  const listId = useId();

  const selected = useMemo(
    () => options.find((o) => o.value === value) ?? null,
    [options, value]
  );

  const getOptions = () =>
    Array.from(menuRef.current?.querySelectorAll<HTMLButtonElement>('[role="option"]:not(:disabled)') ?? []);

  const reposition = useCallback(() => {
    const trigger = triggerRef.current;
    const menu = menuRef.current;
    if (!trigger || !menu) return;
    const rect = trigger.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    if (rect.bottom <= 0 || rect.top >= vh || rect.right <= 0 || rect.left >= vw) {
      setOpen(false);
      return;
    }

    const margin = 8;
    const gap = 6;
    const previousScroll = menu.scrollTop;
    const shell = trigger.closest(".app-shell");
    const parsedScale = shell ? parseFloat(getComputedStyle(shell).getPropertyValue("zoom")) : 1;
    const scale = Number.isFinite(parsedScale) && parsedScale > 0 ? parsedScale : 1;
    menu.style.zoom = String(scale);

    // Determine how Chromium maps fixed coordinates when the portal is zoomed.
    menu.style.left = "0px";
    menu.style.top = "0px";
    const width = Math.min(rect.width, Math.max(0, vw - margin * 2));
    menu.style.width = width / scale + "px";
    menu.style.maxHeight = "none";
    const naturalHeight = menu.getBoundingClientRect().height;

    const below = Math.max(0, vh - rect.bottom - gap - margin);
    const above = Math.max(0, rect.top - gap - margin);
    const desired = Math.min(naturalHeight, 320 * scale, vh * 0.5);
    const upward = below < desired && above > below;
    const maxHeight = Math.max(0, Math.min(320 * scale, vh * 0.5, upward ? above : below));
    const height = Math.min(naturalHeight, maxHeight);
    const top = upward ? rect.top - gap - height : rect.bottom + gap;
    const left = Math.max(margin, Math.min(rect.left, vw - width - margin));

    // Probe the coordinate mapping using two assignments; a zero origin is
    // independent of zoom, while 100px reveals the effective multiplier.
    menu.style.left = "100px";
    const probe = menu.getBoundingClientRect().left;
    const coordinateScale = probe > 0 ? probe / 100 : 1;

    menu.style.left = left / coordinateScale + "px";
    menu.style.top = Math.max(margin, top) / coordinateScale + "px";
    menu.style.maxHeight = maxHeight / scale + "px";
    menu.style.visibility = "visible";
    menu.dataset.placement = upward ? "top" : "bottom";
    menu.scrollTop = previousScroll;
  }, []);

  useLayoutEffect(() => {
    if (!open) return;
    if (disabled) {
      setOpen(false);
      return;
    }
    reposition();
    const menu = menuRef.current;
    const current = menu?.querySelector<HTMLElement>('[aria-selected="true"]');
    if (menu && current) {
      const m = menu.getBoundingClientRect();
      const c = current.getBoundingClientRect();
      if (c.bottom > m.bottom || c.top < m.top) {
        const ratio = menu.offsetHeight ? m.height / menu.offsetHeight : 1;
        menu.scrollTop += (c.top - m.top) / (ratio || 1) - menu.clientHeight / 2;
      }
    }
  }, [open, disabled, options, reposition]);

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      const target = e.target as Node;
      if (!rootRef.current?.contains(target) && !menuRef.current?.contains(target)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        setOpen(false);
        triggerRef.current?.focus({ preventScroll: true });
      }
    };
    const onScroll = (e: Event) => {
      if (e.target instanceof Node && menuRef.current?.contains(e.target)) return;
      reposition();
    };
    document.addEventListener("mousedown", onDoc);
    document.addEventListener("keydown", onKey);
    window.addEventListener("resize", reposition);
    window.addEventListener("scroll", onScroll, true);
    window.visualViewport?.addEventListener("resize", reposition);
    const observer = typeof ResizeObserver !== "undefined" ? new ResizeObserver(reposition) : null;
    if (triggerRef.current) observer?.observe(triggerRef.current);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      document.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", reposition);
      window.removeEventListener("scroll", onScroll, true);
      window.visualViewport?.removeEventListener("resize", reposition);
      observer?.disconnect();
    };
  }, [open, reposition]);

  const focusOption = (element: HTMLButtonElement | undefined) => {
    if (!element) return;
    element.focus({ preventScroll: true });
    const menu = menuRef.current;
    if (menu) {
      const m = menu.getBoundingClientRect();
      const r = element.getBoundingClientRect();
      const ratio = menu.offsetHeight ? m.height / menu.offsetHeight : 1;
      if (r.top < m.top) menu.scrollTop -= (m.top - r.top) / (ratio || 1);
      else if (r.bottom > m.bottom) menu.scrollTop += (r.bottom - m.bottom) / (ratio || 1);
    }
  };

  const onControlKeyDown = (e: React.KeyboardEvent) => {
    if (disabled) return;
    const items = getOptions();
    const active = items.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) {
        setOpen(true);
        // Focus is moved into the menu by the effect below on the next frame.
        pendingFocus.current = e.key === "ArrowUp" ? "last" : "selected";
        return;
      }
      if (!items.length) return;
      const chosen = items.findIndex((item) => item.getAttribute("aria-selected") === "true");
      const next = active < 0
        ? (e.key === "ArrowUp" ? items.length - 1 : Math.max(0, chosen))
        : (active + (e.key === "ArrowDown" ? 1 : -1) + items.length) % items.length;
      focusOption(items[next]);
    } else if (open && (e.key === "Home" || e.key === "End")) {
      e.preventDefault();
      focusOption(e.key === "Home" ? items[0] : items[items.length - 1]);
    } else if (open && e.key === "Tab") {
      if (e.target === triggerRef.current && !e.shiftKey && items.length) {
        e.preventDefault();
        focusOption(items[0]);
      } else if (active === 0 && e.shiftKey) {
        e.preventDefault();
        triggerRef.current?.focus({ preventScroll: true });
      } else if (active === items.length - 1 && !e.shiftKey && active >= 0) {
        // Return to the trigger so the browser continues tabbing from its
        // original location in the document.
        triggerRef.current?.focus({ preventScroll: true });
        setOpen(false);
      } else if (active < 0 && e.shiftKey) {
        setOpen(false);
      }
    }
  };
  const pendingFocus = useRef<"last" | "selected" | null>(null);

  useEffect(() => {
    if (!open || !pendingFocus.current) return;
    const items = getOptions();
    const direction = pendingFocus.current;
    pendingFocus.current = null;
    const chosen = items.find((item) => item.getAttribute("aria-selected") === "true");
    focusOption(direction === "last" ? items[items.length - 1] : chosen ?? items[0]);
  }, [open]);

  return (
    <div
      className={"fluent-select-wrap" + (open ? " open" : "") + (disabled ? " disabled" : "") + (className ? " " + className : "")}
      ref={rootRef}
      onKeyDown={onControlKeyDown}
      onBlur={(e) => {
        const next = e.relatedTarget as Node | null;
        if (open && next && !rootRef.current?.contains(next) && !menuRef.current?.contains(next)) {
          setOpen(false);
        }
      }}
    >
      <button
        ref={triggerRef}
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
      {open && typeof document !== "undefined" && createPortal(
        <ul
          ref={menuRef}
          className="fluent-select-menu"
          role="listbox"
          id={listId}
          aria-label={ariaLabel}
          style={{ position: "fixed", top: 0, left: 0, zIndex: 10000, visibility: "hidden" }}
          onMouseDown={(e) => {
            // Keep focus stable when interacting with the menu or its padding.
            if (e.target === e.currentTarget) e.preventDefault();
          }}
        >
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
                    triggerRef.current?.focus({ preventScroll: true });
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
        </ul>,
        document.body
      )}
    </div>
  );
};

export default FluentSelect;
