import React from "react";
import type { AuditEntry } from "../types";

interface Props {
  logs: AuditEntry[];
}

export const AuditLogView: React.FC<Props> = ({ logs }) => {
  return (
    <div>
      <div className="section-header" style={{ marginTop: 0 }}>
        <h3>结构化不可篡改审计日志（JSONL 追加写入，共 {logs.length} 条）</h3>
      </div>

      {logs.length === 0 ? (
        <div className="metric-card" style={{ textAlign: "center", padding: 36, color: "var(--text-secondary)" }}>
          尚无系统变更记录。当你通过安全工作流修改设置、启用一键替代或恢复快照时，所有操作都会在此留痕。
        </div>
      ) : (
        <table className="data-table">
          <thead>
            <tr>
              <th>时间</th>
              <th>动作</th>
              <th>风险</th>
              <th>结果</th>
              <th>关联快照</th>
              <th>详情</th>
            </tr>
          </thead>
          <tbody>
            {logs.map((entry) => (
              <tr key={entry.id}>
                <td style={{ whiteSpace: "nowrap", fontSize: 12 }}>
                  {new Date(entry.timestamp).toLocaleString()}
                </td>
                <td style={{ fontFamily: "var(--font-mono)", fontSize: 12 }}>{entry.action}</td>
                <td>
                  <span className={`badge risk-${entry.risk_level.toLowerCase()}`}>{entry.risk_level}</span>
                </td>
                <td>
                  {entry.success ? (
                    <span className="badge badge-native">已验证提交</span>
                  ) : entry.rolled_back ? (
                    <span className="badge badge-uri">已自动回滚</span>
                  ) : (
                    <span className="badge risk-critical">失败</span>
                  )}
                </td>
                <td style={{ fontFamily: "var(--font-mono)", fontSize: 11.5 }}>
                  {entry.snapshot_id ?? "—"}
                </td>
                <td style={{ color: "var(--text-secondary)" }}>{entry.details}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
};
