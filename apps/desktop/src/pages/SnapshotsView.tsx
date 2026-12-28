import React, { useState } from "react";
import {
  formatSettingValue,
  type SnapshotDiff,
  type SnapshotSummary,
} from "../types";
import { tx, txBackend, locTitleById } from "../locale";

interface Props {
  snapshots: SnapshotSummary[];
  activeDiff: SnapshotDiff | null;
  onCreateSnapshot: (name: string, desc: string) => void;
  onDiffSnapshot: (id: string) => void;
  onPlanRestore: (id: string) => void;
}

export const SnapshotsView: React.FC<Props> = ({
  snapshots,
  activeDiff,
  onCreateSnapshot,
  onDiffSnapshot,
  onPlanRestore,
}) => {
  const [name, setName] = useState("");
  const [desc, setDesc] = useState("");

  return (
    <div className="page-stack">
      <div className="metric-card">
        <div style={{ fontWeight: 700, fontSize: 15, marginBottom: 6 }}>
          {tx("创建系统配置快照（支持 SHA-256 完整性校验与差异恢复）")}</div>
        <p style={{ fontSize: 12.5, color: "var(--text-secondary)", marginBottom: 14, lineHeight: 1.55 }}>
          {tx("注：配置版本管理记录所有受控可恢复设置项的状态，用于快速对比与安全回滚；并非完整系统磁盘映像或 Windows System Restore 的替代品。")}</p>
        <div className="toolbar-row">
          <input
            className="fluent-input"
            style={{ flex: "1 1 200px" }}
            placeholder={tx("快照名称（例如：游戏优化前备份）")}
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <input
            className="fluent-input"
            style={{ flex: "2 1 260px" }}
            placeholder={tx("备注说明（可选）")}
            value={desc}
            onChange={(e) => setDesc(e.target.value)}
          />
          <button
            className="btn btn-primary"
            onClick={() => {
              onCreateSnapshot(
                name.trim() || `${tx("手动快照 ")}${new Date().toLocaleTimeString()}`,
                desc.trim() || tx("用户手动创建的配置快照")
              );
              setName("");
              setDesc("");
            }}
          >
            {tx("创建快照")}</button>
        </div>
      </div>

      {activeDiff && (
        <div className="metric-card" style={{ borderColor: "var(--accent-border)" }}>
          <div className="section-header" style={{ marginTop: 0, marginBottom: 12 }}>
            <div>
              <div style={{ fontWeight: 700, fontSize: 15 }}>
                {tx("差异对比：")}{txBackend(activeDiff.snapshot_name)} {tx(" vs 当前系统状态")}</div>
              <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 3 }}>
                {tx("共对比 ")}{activeDiff.total_compared}  {tx("项 · 发现")} {activeDiff.changed_entries.length}  {tx("项变更 ·")} {activeDiff.unchanged_count} {tx(" 项一致")}</div>
            </div>
            {activeDiff.changed_entries.length > 0 && (
              <button
                className="btn btn-primary"
                onClick={() => onPlanRestore(activeDiff.snapshot_id)}
              >
                {tx("生成安全恢复计划 (")}{activeDiff.changed_entries.length} {tx(" 项)")}</button>
            )}
          </div>

          {activeDiff.changed_entries.length === 0 ? (
            <div style={{ fontSize: 13, color: "var(--text-secondary)" }}>
              {tx("当前配置与该快照完全一致，无需恢复。")}</div>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <colgroup>
                  <col style={{ width: "30%" }} />
                  <col style={{ width: "22%" }} />
                  <col style={{ width: "22%" }} />
                  <col style={{ width: "14%" }} />
                  <col style={{ width: "12%" }} />
                </colgroup>
                <thead>
                  <tr>
                    <th>{tx("设置项")}</th>
                    <th>{tx("快照记录值")}</th>
                    <th>{tx("当前系统值")}</th>
                    <th className="col-badge">{tx("风险")}</th>
                    <th className="col-badge">{tx("可恢复")}</th>
                  </tr>
                </thead>
                <tbody>
                  {activeDiff.changed_entries.map((entry) => (
                    <tr key={entry.setting_id}>
                      <td className="col-strong col-ellipsis" title={locTitleById(entry.setting_id, entry.title_zh)}>{locTitleById(entry.setting_id, entry.title_zh)}</td>
                      <td className="col-ellipsis" style={{ color: "var(--accent)", fontWeight: 600 }} title={formatSettingValue(entry.snapshot_value)}>
                        {formatSettingValue(entry.snapshot_value)}
                      </td>
                      <td className="col-ellipsis" title={formatSettingValue(entry.current_value)}>
                        {formatSettingValue(entry.current_value)}
                      </td>
                      <td className="col-badge">
                        <span className={`badge risk-${entry.risk_level.toLowerCase()}`}>{entry.risk_level}</span>
                      </td>
                      <td className="col-badge">
                        <span className={`badge ${entry.recoverable ? "badge-native" : "badge-readonly"}`}>
                          {entry.recoverable ? tx("是") : tx("否")}
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {snapshots.length === 0 && (
        <div className="metric-card empty-state-card">
          {tx("还没有配置快照。点击上方“创建快照”保存当前可恢复设置的状态，之后可以对比差异或恢复。")}</div>
      )}
      <div className="settings-list">
        {snapshots.map((snap) => (
          <div key={snap.id} className="setting-card">
            <div className="setting-info">
              <div className="setting-title-row">
                <span className="setting-title">{txBackend(snap.name)}</span>
                <span className="badge badge-managed">{txBackend(snap.trigger)}</span>
                <span className={`badge ${snap.integrity_valid ? "badge-native" : "risk-critical"}`}>
                  {snap.integrity_valid ? tx("SHA-256 校验通过") : tx("校验异常")}
                </span>
              </div>
              <div className="setting-desc">{txBackend(snap.description)}</div>
              <div className="setting-meta">
                <span>{tx("捕获")} {snap.item_count}  {tx("项可恢复设置")}</span>
                <span>·</span>
                <span>{new Date(snap.created_at).toLocaleString()}</span>
                <span className="setting-hint">SHA-256: {snap.checksum_sha256.slice(0, 16)}…</span>
              </div>
            </div>
            <div className="setting-control">
              <button className="btn" onClick={() => onDiffSnapshot(snap.id)}>
                {tx("对比当前差异")}</button>
              <button className="btn btn-primary" onClick={() => onPlanRestore(snap.id)}>
                {tx("恢复此快照")}</button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};
