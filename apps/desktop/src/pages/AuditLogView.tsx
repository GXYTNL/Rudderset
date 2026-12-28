import React from "react";
import type { AuditEntry } from "../types";
import { tx, txBackend } from "../locale";

interface Props {
  logs: AuditEntry[];
}

export const AuditLogView: React.FC<Props> = ({ logs }) => {
  return (
    <div className="page-stack">
      <div className="section-header" style={{ marginTop: 0 }}>
        <h3>
          {tx("结构化不可篡改审计日志")}<span className="advanced-count">{tx("JSONL 追加写入 · 共")} {logs.length}  {tx("条")}</span>
        </h3>
      </div>

      {logs.length === 0 ? (
        <div className="metric-card empty-state-card">
          {tx("尚无系统变更记录。当你通过安全工作流修改设置、启用一键替代或恢复快照时，所有操作都会在此留痕。")}</div>
      ) : (
        <div className="table-wrap">
          <table className="data-table">
            <colgroup>
              <col style={{ width: "17%" }} />
              <col style={{ width: "18%" }} />
              <col style={{ width: "10%" }} />
              <col style={{ width: "13%" }} />
              <col style={{ width: "14%" }} />
              <col style={{ width: "28%" }} />
            </colgroup>
            <thead>
              <tr>
                <th>{tx("时间")}</th>
                <th>{tx("动作")}</th>
                <th className="col-badge">{tx("风险")}</th>
                <th className="col-badge">{tx("结果")}</th>
                <th>{tx("关联快照")}</th>
                <th>{tx("详情")}</th>
              </tr>
            </thead>
            <tbody>
              {logs.map((entry) => (
                <tr key={entry.id}>
                  <td className="col-mono col-nowrap" style={{ fontSize: 12 }}>
                    {new Date(entry.timestamp).toLocaleString()}
                  </td>
                  <td className="col-mono col-strong col-ellipsis" title={entry.action}>
                    {entry.action}
                  </td>
                  <td className="col-badge">
                    <span className={`badge risk-${entry.risk_level.toLowerCase()}`}>{entry.risk_level}</span>
                  </td>
                  <td className="col-badge">
                    {entry.success ? (
                      <span className="badge badge-native">{tx("已验证提交")}</span>
                    ) : entry.rolled_back ? (
                      <span className="badge badge-uri">{tx("已自动回滚")}</span>
                    ) : (
                      <span className="badge risk-critical">{tx("失败")}</span>
                    )}
                  </td>
                  <td className="col-mono col-muted col-ellipsis" title={entry.snapshot_id ?? "—"}>
                    {entry.snapshot_id ?? "—"}
                  </td>
                  <td className="col-muted col-ellipsis" title={txBackend(entry.details)}>
                    {txBackend(entry.details)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};
