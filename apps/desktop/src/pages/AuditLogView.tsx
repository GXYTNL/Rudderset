import React from "react";
import type { AuditEntry } from "../types";

interface Props {
  logs: AuditEntry[];
}

export const AuditLogView: React.FC<Props> = ({ logs }) => {
  return (
    <div className="page-stack">
      <div className="section-header" style={{ marginTop: 0 }}>
        <h3>
          结构化不可篡改审计日志
          <span className="advanced-count">JSONL 追加写入 · 共 {logs.length} 条</span>
        </h3>
      </div>

      {logs.length === 0 ? (
        <div className="metric-card empty-state-card">
          尚无系统变更记录。当你通过安全工作流修改设置、启用一键替代或恢复快照时，所有操作都会在此留痕。
        </div>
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
                <th>时间</th>
                <th>动作</th>
                <th className="col-badge">风险</th>
                <th className="col-badge">结果</th>
                <th>关联快照</th>
                <th>详情</th>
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
                      <span className="badge badge-native">已验证提交</span>
                    ) : entry.rolled_back ? (
                      <span className="badge badge-uri">已自动回滚</span>
                    ) : (
                      <span className="badge risk-critical">失败</span>
                    )}
                  </td>
                  <td className="col-mono col-muted col-ellipsis" title={entry.snapshot_id ?? "—"}>
                    {entry.snapshot_id ?? "—"}
                  </td>
                  <td className="col-muted col-ellipsis" title={entry.details}>
                    {entry.details}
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
