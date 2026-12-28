import React, { useEffect, useRef, useState } from "react";
import appIcon from "../assets/app-icon.png";
import type { AppMode } from "../types";
import type { AccentId, DensityMode, MaterialStyle, ThemePreference } from "../uiPrefs";

export interface SetupChoices {
  theme: ThemePreference;
  accent: AccentId;
  density: DensityMode;
  material: MaterialStyle;
  mode: AppMode;
}

interface Props {
  initial: SetupChoices;
  firstRun: boolean;
  accents: { id: AccentId; color: string; label: string }[];
  onPreview: (choices: SetupChoices) => void;
  onFinish: (choices: SetupChoices) => void;
  onCancel?: () => void;
}

export const SetupDialog: React.FC<Props> = ({
  initial,
  firstRun,
  accents,
  onPreview,
  onFinish,
  onCancel,
}) => {
  const [choices, setChoices] = useState<SetupChoices>(initial);
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (scrollRef.current) scrollRef.current.scrollTop = 0;
  }, []);

  const update = (patch: Partial<SetupChoices>) => {
    setChoices((prev) => {
      const next = { ...prev, ...patch };
      onPreview(next);
      return next;
    });
  };

  return (
    <div className="modal-backdrop setup-backdrop">
      <div className="modal-panel setup-dialog" role="dialog" aria-modal="true" aria-labelledby="setup-title">
        <div className="setup-scroll" ref={scrollRef}>
        <div className="setup-header">
          <img className="setup-logo" src={appIcon} alt="" width={56} height={56} draggable={false} />
          <h2 id="setup-title">{firstRun ? "欢迎使用 Rudderset" : "初始化设置"}</h2>
          <p>
            {firstRun
              ? <>先完成几项外观与模式的初始化配置。这些选择会保存下来，下次打开软件时自动沿用，之后也<span className="nowrap-phrase">可以随时修改。</span></>
              : "修改外观与模式偏好。保存后会立即生效，并在下次启动时沿用。"}
          </p>
        </div>

        <div className="setup-section">
          <div className="setup-label">主题</div>
          <div className="setup-options" role="radiogroup" aria-label="主题">
            {(
              [
                ["light", "浅色", "始终使用浅色界面"],
                ["dark", "深色", "始终使用深色界面"],
                ["system", "跟随 Windows", "随 Windows 的浅色/深色设置变化"],
              ] as [ThemePreference, string, string][]
            ).map(([id, label, hint]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={choices.theme === id}
                className={"setup-option" + (choices.theme === id ? " selected" : "")}
                onClick={() => update({ theme: id })}
              >
                <span className={"setup-theme-preview theme-preview-" + id} aria-hidden="true">
                  {id !== "dark" && (
                    <span className="theme-preview-pane is-light">
                      <span className="theme-preview-card" />
                    </span>
                  )}
                  {id !== "light" && (
                    <span className="theme-preview-pane is-dark">
                      <span className="theme-preview-card" />
                    </span>
                  )}
                </span>
                <span className="setup-option-title">{label}</span>
                <span className="setup-option-hint">{hint}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="setup-section">
          <div className="setup-label">强调色</div>
          <div className="setup-accents" role="radiogroup" aria-label="强调色">
            {accents.map((a) => (
              <button
                key={a.id}
                type="button"
                role="radio"
                aria-checked={choices.accent === a.id}
                className={"setup-accent" + (choices.accent === a.id ? " selected" : "")}
                onClick={() => update({ accent: a.id })}
                title={a.label}
              >
                <span className="setup-accent-dot" style={{ background: a.color }} />
                <span>{a.label}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="setup-section">
          <div className="setup-label">使用模式</div>
          <div className="setup-options two" role="radiogroup" aria-label="使用模式">
            {(
              [
                ["STANDARD", "标准模式", "隐藏高级系统策略，适合日常使用"],
                ["ADVANCED", "高级模式", "显示高级系统策略与管理项"],
              ] as [AppMode, string, string][]
            ).map(([id, label, hint]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={choices.mode === id}
                className={"setup-option" + (choices.mode === id ? " selected" : "")}
                onClick={() => update({ mode: id })}
              >
                <span className="setup-option-title">{label}</span>
                <span className="setup-option-hint">{hint}</span>
              </button>
            ))}
          </div>
          <div className="setup-note">
            高级模式不会自动提升管理员权限，也不会跳过风险预览、快照与二次确认。
          </div>
        </div>

        <div className="setup-section">
          <div className="setup-label">界面密度</div>
          <div className="setup-options two" role="radiogroup" aria-label="界面密度">
            {(
              [
                ["standard", "标准", "默认间距，阅读更轻松"],
                ["compact", "紧凑", "更小的间距，一屏显示更多内容"],
              ] as [DensityMode, string, string][]
            ).map(([id, label, hint]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={choices.density === id}
                className={"setup-option" + (choices.density === id ? " selected" : "")}
                onClick={() => update({ density: id })}
              >
                <span className="setup-option-title">{label}</span>
                <span className="setup-option-hint">{hint}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="setup-section">
          <div className="setup-label">材质风格</div>
          <div className="setup-options two material-options" role="radiogroup" aria-label="材质风格">
            {(
              [
                ["soft-glass", "柔光玻璃", "通透的液态玻璃，边缘有细腻的折射高光"],
                ["frosted", "轻透磨砂", "更柔和的磨砂质感，背景更朦胧安静"],
              ] as [MaterialStyle, string, string][]
            ).map(([id, label, hint]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={choices.material === id}
                className={"setup-option material-option" + (choices.material === id ? " selected" : "")}
                onClick={() => update({ material: id })}
              >
                <span className={"material-preview material-preview-" + id} aria-hidden="true">
                  <span className="material-preview-pill" />
                </span>
                <span className="setup-option-title">{label}</span>
                <span className="setup-option-hint">{hint}</span>
              </button>
            ))}
          </div>
        </div>

        </div>

        <div className="setup-footer">
          {!firstRun && onCancel && (
            <button type="button" className="btn" onClick={onCancel}>
              取消
            </button>
          )}
          <button type="button" className="btn btn-primary btn-confirm" onClick={() => onFinish(choices)}>
            {firstRun ? "完成设置并开始使用" : "保存"}
          </button>
        </div>
      </div>
    </div>
  );
};
