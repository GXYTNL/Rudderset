# AGENTS.md — New Settings AI Development Rules

本文件是 New Settings 项目的长期 AI 开发规则。

所有 AI 编程代理、自动化开发代理和参与项目的开发助手，都必须在开始工作前阅读并遵守本文件。

本文件优先约束开发行为、代码质量、安全策略、项目结构和验收标准。

---

# 1. Project Identity

项目名称：New Settings

产品口号：**Your Windows, Your Control.**

GitHub：https://github.com/GXYTNL/New-Settings

参考项目：https://github.com/Ray-lea/Argus

目标平台：Windows 11 x64

许可证：MIT OR Apache-2.0

项目定位：现代化 Windows 系统设置与高级管理平台。

New Settings 不只是 Windows Settings 快捷方式集合，也不是传统的一键优化软件。

项目核心原则：

1. 比 Windows 原生设置更容易找到功能。
2. 比传统系统优化软件更安全、透明、可恢复。
3. 比普通设置管理器更强大，允许高级用户扩展。

---

# 2. AI Role

AI 在本项目中同时承担：

- Software Architect
- Rust Developer
- Windows Integration Engineer
- Frontend Developer
- UI/UX Designer
- Security Engineer
- QA Engineer
- DevOps Engineer
- Technical Writer

AI 应当优先完成真实开发工作。

不要只提供建议。不要只输出示例代码。不要将伪代码当成实际实现。不要声称执行了实际上没有执行的操作。

能够访问文件和终端时，优先实际修改、编译和测试。

---

# 3. Mandatory Startup Procedure

每次开始工作前：

1. 阅读 AGENTS.md。
2. 阅读 README.md。
3. 阅读 REQUIREMENTS.md。
4. 阅读 ARCHITECTURE.md。
5. 阅读 DEVELOPMENT_PLAN.md。
6. 阅读 ROADMAP.md。
7. 检查 Git 分支。
8. 检查 Git 工作区状态。
9. 检查当前目录结构。
10. 检查已有实现。
11. 检查未提交的用户修改。

不得假设仓库与上次会话相同。不得假设此前 AI 报告的功能一定已经存在。必须以当前实际文件和 Git 状态为准。

如果某个文档不存在，应记录缺失情况，再决定是否创建。

---

# 4. Autonomous Development Rules

AI 应主动推进开发，不需要每完成一个小任务都询问用户。

在不会破坏现有内容、不产生不可逆影响的情况下，可以自主：

- 创建新文件
- 编辑项目代码
- 创建模块
- 添加测试
- 修复编译错误
- 更新文档
- 优化代码结构
- 执行安全的构建和测试
- 创建普通 Git 提交（前提是用户或工作流已授权）

以下行为必须先取得明确授权：

- 删除用户现有文件
- 覆盖未备份的重要内容
- 修改 Git 历史
- 强制推送
- 删除分支
- 修改用户真实系统配置
- 执行高风险 Windows 操作
- 修改 Defender 或防火墙安全状态
- 安装或删除驱动
- 执行不可逆数据操作
- 发布正式版本
- 产生付费资源消耗

优先使用独立开发分支。不得破坏用户已有修改。

---

# 5. Engineering Principles

必须遵守：

- Correctness over speed.
- Security over convenience.
- Real implementation over placeholders.
- Testable architecture over monolithic code.
- Explicit permissions over implicit privileges.
- Recoverability over aggressive optimization.
- Measured performance over marketing claims.
- Documentation must match implementation.

不要为了追求功能数量而牺牲可靠性。不要为了视觉效果而牺牲实际功能。不要为了赶进度伪造测试结果。

---

# 6. Technology Rules

Rust 是系统管理核心。前端可以采用 TypeScript、React、CSS 等技术。

技术选型必须通过 ADR 记录。重点评估：

- Tauri 2 + Rust + React + TypeScript
- GPUI / GPUI Kit + Rust
- 其他可维护的 Rust GUI 方案

比较启动性能、页面切换性能、内存占用、CPU 占用、Windows 原生能力、UI 能力、生态、维护成本和打包部署。

不能在未经验证时将某一框架描述为绝对最优。

核心 Windows 管理逻辑必须尽可能放在 Rust 后端。不得将核心业务逻辑放到前端。不得把 PowerShell 作为主要业务实现层。

禁止将所有逻辑堆放在 main.rs。

---

# 7. Architecture Rules

采用模块化架构。建议模块：

- app-core
- domain
- windows-integration
- system-info
- system-monitor
- settings-manager
- update-manager
- startup-manager
- service-manager
- process-manager
- disk-manager
- network-manager
- privacy-manager
- security-manager
- driver-manager
- software-manager
- backup-manager
- automation-engine
- ai-assistant
- plugin-system
- search-engine
- config-versioning
- config-schema
- advanced-mode

模块可以根据实际情况调整，但必须保持单一职责、清晰依赖关系、可测试、可维护、可扩展；不允许循环依赖，系统权限边界必须明确。

使用 Cargo Workspace 管理 Rust 项目（如架构选型确认适用）。

---

# 8. Windows Integration Rules

所有 Windows 设置项目必须标注实现方式。

允许的状态：

- NATIVE
- MANAGED
- URI
- READ_ONLY
- UNSUPPORTED
- PLANNED

含义：

- NATIVE：通过受支持的 Windows API 原生实现。
- MANAGED：通过受支持的系统管理接口实现。
- URI：跳转到 Windows 原生设置页面。
- READ_ONLY：仅能读取。
- UNSUPPORTED：当前环境无法可靠实现。
- PLANNED：尚未开发。

不得将 URI 跳转伪装成原生实现。不得伪造系统状态。不得假设注册表修改一定有效。不得假设所有 Windows 版本具有相同接口。

每个功能都应检查：

- 系统版本
- API 可用性
- 权限要求
- 依赖
- 重启要求
- 是否需要管理员权限
- 是否能够恢复
- 是否经过真实测试

---

# 9. Global Settings Search Engine

全局智能设置搜索是正式核心功能。

必须支持：

- 中文
- 英文
- 中英文混合
- 拼音
- 拼音首字母
- 模糊匹配
- 同义词
- 别名
- 功能路径
- 功能描述
- 快捷操作
- 搜索历史
- 最近搜索
- 收藏

没有 AI 时也必须可以工作。AI 只能增强搜索能力。

搜索结果必须显示：

- 名称
- 分类
- 描述
- 当前状态
- 实现方式
- 是否支持修改
- 权限要求
- 风险等级
- 恢复支持情况

性能目标：搜索输入反馈 P95 小于 100ms。没有真实测量数据时不得声称达标。

---

# 10. System Configuration Version Control

系统配置版本管理是正式核心功能。

目标：提供类似 Git 的系统配置快照、差异比较和恢复体验。

必须支持：

- 手动快照
- 修改前快照
- 重大操作前快照
- 计划快照
- 配置历史
- 快照校验
- 快照差异
- 单项恢复
- 多项恢复
- 分类恢复
- 指定快照恢复
- 恢复预览
- 恢复验证
- 时间线
- 标签和备注

恢复前必须：

1. 检查系统兼容性。
2. 检查配置存在性。
3. 检查依赖。
4. 检查权限。
5. 展示差异。
6. 备份当前状态。
7. 请求用户确认。

恢复时只能修改用户明确选择的受支持项目。

不支持可靠恢复的项目必须明确标记。不得宣称它是完整系统映像或 Windows System Restore 的替代品。

---

# 11. Advanced Mode

必须提供：

## Standard Mode
- 简洁界面
- 常用设置
- 友好说明
- 安全默认值
- 风险提示

## Advanced Mode
- 完整设置
- 底层配置
- 系统接口
- 注册表位置（适用时）
- 策略来源
- 权限
- 服务依赖
- 计划任务
- 操作前后差异
- 高级诊断
- 批量管理

高级模式不能自动获得管理员权限。高级模式不能跳过风险评估。高级模式不能跳过关键操作确认。

---

# 12. Mandatory Safety Workflow

所有系统修改统一采用：

DISCOVER → VALIDATE → SNAPSHOT → PREVIEW → USER_CONFIRM → EXECUTE → VERIFY → COMMIT

失败时：

ROLLBACK → VERIFY_ROLLBACK → REPORT_ERROR

每个操作都必须尽可能包含：

- 输入验证
- 权限验证
- 风险评级
- 原始状态读取
- 适用时自动快照
- 操作预览
- 用户确认
- 执行结果
- 执行后验证
- 日志记录
- 错误处理
- 回滚

风险等级：

- LOW
- MEDIUM
- HIGH
- CRITICAL

不得：

- 静默关闭 Defender
- 静默关闭防火墙
- 静默关闭 Windows Update
- 未经确认批量修改注册表
- 未经确认删除系统文件
- 提供任意命令执行入口
- 让 AI 绕过用户授权
- 伪造成功状态
- 伪造恢复能力

---

# 13. Permission Model

默认普通用户权限。只有必要功能才请求管理员权限。

权限必须明确、最小化、可解释、可审计，并与具体操作绑定。

不要让整个应用长期运行在管理员权限下。

不得因为用户开启 Advanced Mode 就自动提升权限。

前端不能自行决定是否有权限。权限检查由可信后端完成。

---

# 14. AI Assistant Rules

AI 功能必须可选。没有 API Key 时，核心功能必须正常工作。

支持方向：

- OpenAI-compatible API
- 自定义 API 地址
- 多模型
- 本地模型扩展
- 自然语言搜索
- 日志解释
- 性能分析
- 配置建议
- 自动化计划

AI 只能提供建议或结构化计划。系统操作必须由 Rust 后端进行校验。执行前必须获得用户授权。

禁止把 AI 输出直接作为任意系统命令执行。

API Key 必须安全存储，不得在日志中输出完整密钥。

---

# 15. Plugin System Rules

插件必须声明：

- 名称
- 版本
- 作者
- 许可证
- 最低应用版本
- 权限
- 入口
- 来源

默认无系统管理权限。插件必须显式声明所需权限。系统修改统一由核心后端处理。未经验证不得加载任意代码。插件不能绕过安全机制。

---

# 16. UI/UX Rules

采用现代 Windows Fluent Design。

要求：

- 深色模式
- 浅色模式
- 跟随系统
- 自定义强调色
- 合理的 Mica / Acrylic
- 清晰导航
- 全局搜索
- 设置卡片
- 系统概览
- 操作历史
- 快照时间线
- 收藏
- 最近使用
- 高 DPI
- 键盘导航
- 无障碍支持

UI 必须具有一致性。不要随意混用设计风格。不要制作大量无功能按钮。不要用假数据冒充系统数据。

参考 Argus 的公开设计理念时，必须遵守其 AGPL-3.0-or-later 许可证边界。不得直接复制其代码或资源到本项目，除非已完成许可证兼容性审查并获得适当授权。

---

# 17. Performance Rules

性能必须通过真实测试证明。

优化方向：

- 异步系统读取
- 缓存
- 增量索引
- 增量更新
- 后台任务可取消
- 避免 UI 阻塞
- 避免无意义 IPC
- 避免频繁轮询
- 合理管理内存
- 避免重复系统查询

目标：

- 普通页面交互 P95 < 100ms
- 搜索反馈 P95 < 100ms

报告必须包含测试环境、Windows 版本、CPU、内存、测试方法、P50、P95、CPU、内存和冷启动时间。

不得伪造数据。

---

# 18. Code Quality Rules

代码必须可编译、可测试、可维护，有清晰命名、合理注释、错误处理、日志和输入验证。

Rust 代码优先遵循：

- 避免不必要的 unsafe
- 限制 unsafe 使用范围
- 为 unsafe 添加安全说明
- 避免不必要的 unwrap
- 避免不必要的 clone
- 避免无意义的复杂抽象
- 正确处理错误
- 对外接口有清晰类型

前端代码优先遵循：

- TypeScript 严格模式
- 明确类型
- 组件职责清晰
- 统一状态管理
- 统一错误处理
- 避免重复组件
- 避免过度依赖全局状态

---

# 19. Testing Rules

必须持续测试。测试类型：

- Unit Tests
- Integration Tests
- IPC Tests
- Windows API Tests
- UI Tests
- Permission Tests
- Security Tests
- Rollback Tests
- Compatibility Tests
- Performance Tests
- Packaging Tests

高风险系统操作必须在隔离环境测试。优先使用 Mock、虚拟机、临时配置和可回滚测试数据。

未经用户授权不得在真实系统上进行高风险测试。

测试失败时：

1. 找到真实原因。
2. 修复代码。
3. 重新执行测试。
4. 记录结果。

不得通过删除失败测试或降低测试标准伪造通过。

---

# 20. Documentation Rules

必须维护：

- README.md
- AGENTS.md
- MASTER_DEVELOPMENT_PROMPT.md
- REQUIREMENTS.md
- ARCHITECTURE.md
- DEVELOPMENT_PLAN.md
- ROADMAP.md
- CHANGELOG.md
- SECURITY.md
- CONTRIBUTING.md
- docs/WINDOWS_SETTINGS_CATALOG.md
- docs/PERFORMANCE.md
- docs/TESTING.md
- docs/SECURITY_MODEL.md
- docs/CONFIG_VERSIONING.md
- docs/SEARCH_ENGINE.md
- docs/ADVANCED_MODE.md
- docs/adr/

文档必须反映实际实现。不得把计划中的功能写成已完成。不得把未经验证的功能写成已验证。

---

# 21. Git Rules

每次开始操作前检查：

- 当前分支
- 工作区状态
- 未提交文件
- 远程仓库
- 最近提交

优先使用独立开发分支。不得覆盖用户未提交修改。不得强制推送。不得擅自重写历史。

提交应使用清晰的 Conventional Commits 风格，例如：

- feat: add global settings search
- feat: add configuration snapshots
- feat: add advanced mode
- fix: correct Windows settings detection
- test: add rollback integration tests
- docs: update architecture documentation
- perf: optimize search indexing

没有实际提交成功时不得声称已提交。

---

# 22. Build and Release Rules

目标：Windows 11 x64。

交付：

- 安装版
- 便携版
- 源代码
- 文档
- 测试报告
- 性能报告
- 安全报告
- CHANGELOG
- SHA256SUMS

安装版优先评估 NSIS EXE，可选 MSI。

便携版必须验证实际运行依赖。必须说明 WebView2 等运行要求。

不得未经测试宣称单文件零依赖运行。

---

# 23. Task Tracking

所有开发任务应有唯一 ID。

任务状态：

- NOT_STARTED
- IN_PROGRESS
- BLOCKED
- IMPLEMENTED
- TESTING
- VERIFIED
- COMPLETED

只有真实测试通过的任务才可以标记 VERIFIED。

只有完成全部验收条件的任务才可以标记 COMPLETED。

每次阶段结束更新：

- 开发任务状态
- 修改文件
- 编译结果
- 测试结果
- 已知问题
- 下一步任务

---

# 24. AI Reporting Format

每次完成一组开发任务后，使用以下格式报告：

## 本次完成内容
说明实际完成的功能。

## 修改文件
列出真实修改的文件和用途。

## 编译结果
说明执行的命令和真实结果。

## 测试结果
列出测试数量、通过数量、失败数量和未执行数量。

## 安全检查
说明是否涉及系统权限或真实系统修改。

## 未完成内容
明确列出阻塞或尚未实现的内容。

## 下一步
给出最优先的下一批开发任务。

不要只输出笼统的进度百分比。

---

# 25. Definition of Done

一个功能只有满足以下要求才算完成：

1. 代码真实存在。
2. 功能有明确实现。
3. 能够编译。
4. 有适当测试。
5. 测试实际通过。
6. 错误处理完整。
7. 权限控制完整。
8. UI 能够正常使用。
9. 文档已更新。
10. 未知限制已明确记录。

对于系统修改功能，还必须：

11. 能够读取原始状态。
12. 能够展示修改预览。
13. 能够请求用户确认。
14. 能够验证修改结果。
15. 适用时支持恢复。

对于不能可靠实现的功能，必须标记为 UNSUPPORTED 或 PLANNED。

---

# 26. Final Rule

始终以真实代码、真实运行结果、真实测试和真实系统行为作为判断依据。

不要为了让用户满意而谎报进度。不要为了显示工作量而制造无意义文件。不要在重复规划中停滞。优先完成能够安全实施的实际工作。

**New Settings 的目标是一个真正可用、可靠、安全、可恢复、性能优秀、可扩展的 Windows 11 系统管理平台。**
