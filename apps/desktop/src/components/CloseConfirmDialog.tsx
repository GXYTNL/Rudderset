import React, { useEffect, useState } from "react";
import { IconPower, IconTray } from "./Icons";
import { getStrings } from "../i18n";
import type { AppLanguage } from "../uiPrefs";

interface CloseConfirmDialogProps {
  language: AppLanguage;
  onMinimizeToTray: (remember: boolean) => void;
  onQuitApp: (remember: boolean) => void;
  onCancel: () => void;
}

export const CloseConfirmDialog: React.FC<CloseConfirmDialogProps> = ({
  language,
  onMinimizeToTray,
  onQuitApp,
  onCancel,
}) => {
  const [remember, setRemember] = useState(false);
  const t = getStrings(language).closeDialog;

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onCancel();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onCancel]);

  return (
    <div
      className="modal-overlay"
      role="dialog"
      aria-modal="true"
      aria-labelledby="close-dialog-title"
      onClick={onCancel}
    >
      <div
        className="modal-panel close-confirm-panel"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="close-confirm-header">
          <h2 id="close-dialog-title">{t.title}</h2>
          <p>{t.subtitle}</p>
        </div>

        <div className="close-confirm-actions">
          <button
            type="button"
            className="close-choice-card close-choice-tray"
            onClick={() => onMinimizeToTray(remember)}
          >
            <span className="close-choice-icon">
              <IconTray size={20} />
            </span>
            <span className="close-choice-body">
              <strong>{t.trayTitle}</strong>
              <span>{t.trayDesc}</span>
            </span>
          </button>

          <button
            type="button"
            className="close-choice-card close-choice-exit"
            onClick={() => onQuitApp(remember)}
          >
            <span className="close-choice-icon close-choice-icon-danger">
              <IconPower size={20} />
            </span>
            <span className="close-choice-body">
              <strong>{t.exitTitle}</strong>
              <span>{t.exitDesc}</span>
            </span>
          </button>
        </div>

        <div className="close-confirm-footer">
          <label className="close-remember-label">
            <input
              type="checkbox"
              checked={remember}
              onChange={(e) => setRemember(e.target.checked)}
            />
            <span>{t.remember}</span>
          </label>
          <button type="button" className="btn" onClick={onCancel}>
            {t.cancel}
          </button>
        </div>
      </div>
    </div>
  );
};
