# 离线智能搜索引擎设计 (SEARCH_ENGINE)

由 `crates/search-engine` 实现，零外部 AI 依赖：
1. 中文/英文标题精确与包含匹配
2. 同义词/别名表匹配
3. 全拼（如 `jiantieban`）与拼音首字母（如 `rwldq`、`yyssms`）匹配
4. 离线自然语言意图映射（如「屏幕太亮了想护眼」→ 深色模式）
5. 长度 ≥ 4 的子序列与 Levenshtein 编辑距离容错（如 `clipbord` → 剪贴板）
6. 按 `AppMode` 自动过滤 `advanced_only` 项，并记录真实微秒级耗时 `elapsed_us`。
