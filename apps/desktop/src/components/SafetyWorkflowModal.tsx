import React, { useState } from "react";
import type { OperationPlan, OperationResult } from "../types";
import { tx, txBackend, locTitleById, isEnglishUi } from "../locale";
import { riskLabel } from "../userFacingText";
import { describeChange, rawValueForDetails } from "../operationPolicy";

interface Props {
  plan: OperationPlan;
  result: OperationResult | null;
  executing: boolean;
  onConfirm: (doubleConfirmInput: string) => void;
  onClose: () => void;
}

export const SafetyWorkflowModal: React.FC<Props> = ({
  plan,
  result,
  executing,
  onConfirm,
  onClose,
}) => {
  const [phrase, setPhrase] = useState("");
  const needsDouble = plan.requires_double_confirm;
  const phraseMatches = !needsDouble || phrase.trim() === (plan.double_confirm_phrase ?? "CONFIRM CRITICAL");
  const en = isEnglishUi();
  const first = plan.changes[0];
  const title = plan.changes.length === 1 && first
    ? (en ? "Confirm change to “" + locTitleById(first.setting_id, first.title_zh) + "”" : "确认修改「" + locTitleById(first.setting_id, first.title_zh) + "」")
    : tx("确认高风险操作");

  return (
    <div className="modal-backdrop" onClick={() => { if (!executing) onClose(); }}>
      <div
        className="modal-panel safety-confirm-compact"
        role="dialog"
        aria-modal="true"
        aria-label={title}
        onClick={(e) => e.stopPropagation()}
      >
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 12, marginBottom: 12 }}>
          <div>
            <h2 style={{ fontSize: 18, fontWeight: 700, margin: 0 }}>{title}</h2>
            <div style={{ display: "flex", gap: 8, marginTop: 8, flexWrap: "wrap" }}>
              <span className={"badge risk-" + plan.highest_risk.toLowerCase()}>
                {tx("风险等级：")}{riskLabel(plan.highest_risk, en)}
              </span>
              {plan.requires_admin && <span className="badge badge-uri">{tx("需管理员权限 (UAC)")}</span>}
            </div>
          </div>
          <button className="btn btn-ghost" aria-label={tx("关闭")} disabled={executing} onClick={onClose}>✕</button>
        </div>

        <div style={{ marginBottom: 12, fontSize: 14, lineHeight: 1.6, overflowWrap: "anywhere" }}>
          {plan.changes.length > 1 ? (
            <p style={{ margin: 0 }}>
              {en
                ? "This will change " + plan.changes.length + " settings, including " + plan.changes.slice(0, 2).map((c) => locTitleById(c.setting_id, c.title_zh)).join(", ") + "."
                : "此操作将更改 " + plan.changes.length + " 项设置，包括「" + plan.changes.slice(0, 2).map((c) => locTitleById(c.setting_id, c.title_zh)).join("」「") + "」等。"}
            </p>
          ) : first ? (
            <p style={{ margin: 0 }}>{describeChange(first)}</p>
          ) : null}
          <p style={{ margin: "8px 0 0", color: "var(--text-secondary)", fontSize: 12.5 }}>
            {plan.changes.some((c) => !c.recoverable)
              ? tx("此操作可能影响系统运行，且部分更改无法自动恢复。")
              : tx("此操作可能影响系统运行，请确认后继续。")}
          </p>
        </div>

        {result ? (
          <div className={result.success ? "setting-meta" : "warning-box"} style={{ marginBottom: 14 }}>
            <div style={{ fontWeight: 700 }}>
              {result.success
                ? tx("操作已完成")
                : result.rolled_back && result.rollback_verified
                ? tx("执行失败，已恢复原设置")
                : tx("执行失败")}
            </div>
          </div>
        ) : (
          needsDouble && (
            <div style={{ marginBottom: 16 }}>
              <label style={{ display: "block", fontSize: 12.5, fontWeight: 600, color: "#ff6b6b", marginBottom: 6 }}>
                {tx("请输入 ")}<code style={{ fontFamily: "var(--font-mono)" }}>{plan.double_confirm_phrase ?? "CONFIRM CRITICAL"}</code>{tx(" 以确认此操作")}
              </label>
              <input
                className="fluent-input"
                style={{ width: "100%" }}
                placeholder={plan.double_confirm_phrase ?? "CONFIRM CRITICAL"}
                value={phrase}
                onChange={(e) => setPhrase(e.target.value)}
              />
            </div>
          )
        )}

        <details className="setting-details safety-tech-details" style={{ marginBottom: 14 }}>
          <summary>{tx("详情")}</summary>
          <div className="setting-details-body">
            {plan.changes.map((ch, idx) => (
              <div key={ch.setting_id + idx} className="setting-details-row" style={{ alignItems: "flex-start" }}>
                <div style={{ minWidth: 0, overflowWrap: "anywhere", display: "grid", gap: 4 }}>
                  <strong>{locTitleById(ch.setting_id, ch.title_zh)}</strong>
                  <span><span className="setting-details-label">{tx("原始值")}： </span><code>{rawValueForDetails(ch, "previous")}</code></span>
                  <span><span className="setting-details-label">{tx("目标值")}： </span><code>{rawValueForDetails(ch, "target")}</code></span>
                </div>
              </div>
            ))}
            <div className="setting-details-row">
              <span className="setting-details-label">{tx("计划编号")}</span>
              <code>{plan.plan_id}</code>
            </div>
            {plan.warnings.map((w, idx) => (
              <div key={idx} className="setting-details-row">
                <span className="setting-details-label">{tx("原始说明")}</span>
                <span>{txBackend(w)}</span>
              </div>
            ))}
            {result?.error_message && (
              <div className="setting-details-row">
                <span>{txBackend(result.error_message)}</span>
              </div>
            )}
          </div>
        </details>

        <div style={{ display: "flex", justifyContent: "flex-end", gap: 10 }}>
          {result ? (
            <button className="btn btn-primary" onClick={onClose}>{tx("完成")}</button>
          ) : (
            <>
              <button className="btn" onClick={onClose} disabled={executing}>{tx("取消")}</button>
              <button
                className={"btn " + (needsDouble ? "btn-danger" : "btn-primary")}
                disabled={executing || !phraseMatches}
                onClick={() => onConfirm(phrase)}
              >
                {executing ? tx("正在执行并回读验证...") : tx("确认更改")}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
};
