import React, { useState } from "react";
import { formatSettingValue, type OperationPlan, type OperationResult } from "../types";
import { tx, txBackend, locTitleById, isEnglishUi } from "../locale";
import { humanizeSafetyNote, riskLabel } from "../userFacingText";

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

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-panel" onClick={(e) => e.stopPropagation()}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 12, marginBottom: 14 }}>
          <div>
            <div style={{ display: "flex", alignItems: "center", gap: 8, marginBottom: 6 }}>
              <span className={`badge risk-${plan.highest_risk.toLowerCase()}`}>
                {tx("风险等级：")}{riskLabel(plan.highest_risk, isEnglishUi())}
              </span>
              {plan.requires_snapshot && <span className="badge badge-managed">{tx("执行前自动快照")}</span>}
              {plan.requires_admin && <span className="badge badge-uri">{tx("需管理员权限 (UAC)")}</span>}
            </div>
            <h2 style={{ fontSize: 18, fontWeight: 700 }}>{txBackend(plan.summary_zh)}</h2>

          </div>
          <button className="btn btn-ghost" onClick={onClose}>✕</button>
        </div>

        {/* Workflow Pipeline Visual */}
        <div style={{ display: "flex", gap: 6, flexWrap: "wrap", marginBottom: 16 }}>
          {([
              ["DISCOVER", "发现"],
              ["VALIDATE", "校验"],
              ["SNAPSHOT", "快照"],
              ["PREVIEW", "预览"],
              ["USER_CONFIRM", "确认"],
              ["EXECUTE", "执行"],
              ["VERIFY", "验证"],
              ["COMMIT", "提交"],
            ] as const).map(([st, label]) => {
            const active = result ? st === result.final_stage : st === "PREVIEW" || st === "USER_CONFIRM";
            return (
              <span
                key={st}
                className="badge"
                style={{
                  background: active ? "var(--accent-soft)" : "var(--bg-input)",
                  color: active ? "var(--accent)" : "var(--text-muted)",
                  border: active ? "1px solid var(--accent-border)" : "1px solid var(--border-subtle)",
                  fontSize: 10.5,
                }}
              >
                {tx(label)}
              </span>
            );
          })}
        </div>

        {/* Planned Diff Preview */}
        <div style={{ marginBottom: 14 }}>
          <div style={{ fontSize: 12.5, fontWeight: 600, color: "var(--text-secondary)", marginBottom: 8 }}>
            {tx("变更预览（共 ")}{plan.changes.length} {tx(" 项）")}</div>
          {plan.changes.map((ch) => (
            <div key={ch.setting_id} className="diff-box">
              <div>
                <div style={{ fontSize: 12, color: "var(--text-muted)" }}>{locTitleById(ch.setting_id, ch.title_zh)}{tx("（原值）")}</div>
                <div style={{ fontWeight: 600, marginTop: 3 }}>{formatSettingValue(ch.previous_value)}</div>
              </div>
              <div style={{ color: "var(--accent)", fontWeight: 700 }}>→</div>
              <div>
                <div style={{ fontSize: 12, color: "var(--text-muted)" }}>{tx("目标值")}</div>
                <div style={{ fontWeight: 600, color: "var(--accent)", marginTop: 3 }}>
                  {formatSettingValue(ch.target_value)}
                </div>
              </div>
            </div>
          ))}
        </div>

        {plan.warnings.length > 0 && (
          <div className="warning-box">
            {plan.warnings.map((w, idx) => {
              const shown = humanizeSafetyNote(txBackend(w), isEnglishUi());
              if (!shown) return null;
              return <div key={idx}>• {shown}</div>;
            })}
          </div>
        )}

        {/* Execution & Verification Result */}
        {result ? (
          <div
            style={{
              padding: "14px 16px",
              borderRadius: "var(--radius-md)",
              background: result.success ? "rgba(46, 204, 113, 0.12)" : "rgba(255, 92, 92, 0.14)",
              border: result.success ? "1px solid rgba(46, 204, 113, 0.35)" : "1px solid rgba(255, 92, 92, 0.4)",
              marginBottom: 16,
            }}
          >
            <div style={{ fontWeight: 700, fontSize: 14, marginBottom: 6 }}>
              {result.success
                ? tx("执行成功并已通过回读验证")
                : result.rolled_back && result.rollback_verified
                ? tx("执行失败 — 已自动回滚并验证恢复原值")
                : tx("执行失败")}
            </div>
            {result.error_message && (
              <div style={{ fontSize: 12.5, marginBottom: 6 }}>{txBackend(result.error_message)}</div>
            )}
            <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
              {tx("审计记录：")}{result.audit_entry_id}
              {result.pre_snapshot_id ? `${tx(" · 保护快照：")}${result.pre_snapshot_id}` : ""}
            </div>
          </div>
        ) : (
          <>
            {needsDouble && (
              <div style={{ marginBottom: 16 }}>
                <label style={{ display: "block", fontSize: 12.5, fontWeight: 600, color: "#ff6b6b", marginBottom: 6 }}>
                  {tx("CRITICAL 级安全确认：请输入 ")}<code style={{ fontFamily: "var(--font-mono)" }}>{plan.double_confirm_phrase}</code> {tx(" 以解锁执行")}</label>
                <input
                  className="fluent-input"
                  style={{ width: "100%" }}
                  placeholder={tx("请输入 CONFIRM CRITICAL")}
                  value={phrase}
                  onChange={(e) => setPhrase(e.target.value)}
                />
              </div>
            )}
          </>
        )}

        <details className="setting-details safety-tech-details" style={{ marginBottom: 14 }}>
          <summary>{tx("详情")}</summary>
          <div className="setting-details-body">
            <div className="setting-details-row">
              <span className="setting-details-label">{tx("计划编号")}</span>
              <code>{plan.plan_id}</code>
            </div>
            <div className="setting-details-row">
              <span className="setting-details-label">{tx("运行模式")}</span>
              <span>{plan.provider_mode === "windows_native" ? tx("Windows 11 原生") : tx("Sandbox 仿真环境")}</span>
            </div>
            {plan.warnings.map((w, idx) => (
              <div key={idx} className="setting-details-row">
                <span className="setting-details-label">{tx("原始说明")}</span>
                <span>{txBackend(w)}</span>
              </div>
            ))}
          </div>
        </details>

        <div style={{ display: "flex", justifyContent: "flex-end", gap: 10 }}>
          {result ? (
            <button className="btn btn-primary" onClick={onClose}>{tx("完成")}</button>
          ) : (
            <>
              <button className="btn" onClick={onClose} disabled={executing}>{tx("取消")}</button>
              <button
                className={`btn ${needsDouble ? "btn-danger" : "btn-primary"}`}
                disabled={executing || !phraseMatches}
                onClick={() => onConfirm(phrase)}
              >
                {executing ? tx("正在执行并回读验证...") : tx("确认并安全执行")}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
};
