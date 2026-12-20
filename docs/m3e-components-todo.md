# Material 3 Expressive (M3E) Components TODO

跟踪 `nsh-m3` 对 Material 3 Expressive 组件与基础设施的实现进度。

---

## Foundations（设计系统基础设施）

- [x] **Color Roles & Dynamic Scheme**（`src/theme/palette.rs`, `roles.rs`）
- [x] **Typography（Baseline 15 + Emphasized 15 + Brand/Plain 字体族）**（`src/theme/typography.rs`）
- [x] **Motion Physics（Spatial / Effects 弹簧曲线）**（`src/theme/motion.rs`）
- [x] **Shape Scale & Morphing（圆角阶梯 + 多边形形变）**（`src/theme/shape.rs`, `src/shape.rs`）
- [x] **Elevation & Shadows**（`src/theme/elevation.rs`）
- [x] **ThemeProvider & ThemeReveal**（`src/theme/provider.rs`, `src/components/theme_reveal.rs`）
- [x] **Ripple & State Layer**（`src/interaction/ripple.rs`）
- [x] **Material Symbols Icons**（`src/icon/`）
- [ ] **Variable Font Custom Axes（`GRAD` / `ROND` / `opsz` / `wdth`）**（等待 NSH 上游 `font-variation-settings` 支持）
- [x] **Extended Shape Library（35 种 M3E 完整几何形状与弹簧形变）**（`src/shape.rs`, `src/components/shape_view.rs`）

---

## 1. 操作类（Actions）

- [x] **Button** `M3E 升级` — 5 样式、5 尺寸（XS–XL）、Round/Square 按压形变（`src/components/button/`）
- [x] **IconButton** `M3E 升级` — 4 样式、5 尺寸、按压形变（`src/components/button/`）
  - [ ] 补充 Toggle 切换态与宽度变体（Narrow / Default / Wide）
- [ ] **ButtonGroup** `M3E 新增` — Standard（弹簧挤压联动）与 Connected（连接式，替代 SegmentedButton）
- [ ] **SplitButton** `M3E 新增` — 主操作按钮 + 展开菜单图标按钮，5 档尺寸与图标旋转形变
- [ ] **FAB（Floating Action Button）** `M3E 升级` — Small / Standard / Medium / Large
- [ ] **Extended FAB** `M3E 升级` — Small / Medium / Large，支持滚动折叠
- [ ] **FAB Menu** `M3E 新增` — 从 FAB 展开 2–6 个二级操作（替代 Speed Dial）

---

## 2. 导航类（Navigation）

- [x] **AppBar（Top App Bar）** `M3E 升级` — 基础顶部栏（`src/components/app_bar.rs`）
  - [ ] 补充 Subtitle 副标题、Center-aligned / Medium / Large 变体与滚动折叠动效
- [x] **Navigation Drawer** `M3 基础` — Modal Drawer（`src/components/drawer.rs`）
- [x] **Sidebar / Navigation Rail** `M3E 升级` — 已有 `Sidebar`（`src/components/sidebar.rs`）
  - [ ] 补充折叠态 `NavigationRail` 与 `ExpandedNavigationRail` 切换
- [ ] **Toolbar** `M3E 新增` — Floating Toolbar（水平/垂直悬浮）与 Docked Toolbar（停靠底部）
- [ ] **Navigation Bar** `M3E 升级` — 底部导航栏（支持垂直/水平项排布与弹簧指示器）
- [ ] **Tabs** `M3 基础` — Primary / Secondary 选项卡 + 弹簧滑动指示条
- [ ] **Search** `M3 基础` — Search Bar + Search View

---

## 3. 反馈与提示类（Communication）

- [x] **LoadingIndicator & ContainedLoadingIndicator** `M3E 新增` — 多边形形变加载指示器（`src/components/loading_indicator.rs`）
- [x] **ProgressIndicator（Linear & Circular）** `M3E 升级` — Determinate / Indeterminate + Wavy 波浪变体（`src/components/progress_indicator.rs`）
- [ ] **Badge** `M3 基础` — Small（圆点）与 Large（数字徽标）
- [ ] **Snackbar** `M3 基础` — 底部短暂提示条（支持操作按钮、关闭按钮与队列）
- [ ] **Tooltip** `M3 基础` — Plain（纯文本）与 Rich（标题+正文+操作）

---

## 4. 容器与展示类（Containment）

- [x] **Card** `M3 基础` — Filled / Elevated / Outlined（`src/components/card.rs`）
- [ ] **List（Expressive）** `M3E 升级` — 标准列表项 + Segmented 分段圆角卡片样式
- [ ] **Dialog** `M3 基础` — Basic Dialog 与 Full-screen Dialog
- [ ] **Bottom Sheet** `M3 基础` — Standard / Modal 底部抽屉 + 弹簧手势
- [ ] **Side Sheet** `M3 基础` — Standard / Modal 右侧详情面板
- [ ] **Carousel** `M3 基础` — Multi-browse / Uncontained / Hero / Full-screen
- [ ] **Divider** `M3 基础` — Horizontal / Vertical（Full-width / Inset / Middle-inset）

---

## 5. 选择类（Selection）

- [x] **Slider** `M3E 升级` — 5 档尺寸、Wavy 播放条、刻度、区间、垂直、数值气泡、弹簧跳跃（`src/components/slider.rs`）
- [x] **Menu（Popup Menu）** `M3E 升级` — `Menu` / `MenuItem` / `MenuDivider`（`src/components/menu.rs`）
  - [ ] 补充 `Submenu` 级联子菜单与 `ContextMenu` 右键菜单
- [ ] **Switch** `M3 基础` — 拨动开关（支持轨道/手柄内嵌图标与弹簧形变）
- [ ] **Checkbox** `M3 基础` — 选中 / 未选 / 半选（Indeterminate）与错误态
- [ ] **RadioButton** `M3 基础` — 单选按钮与 `RadioGroup`
- [ ] **Chip** `M3 基础` — Assist / Filter / Input / Suggestion
- [ ] **DatePicker** `M3 基础` — Docked / Modal 日期与日期范围选择器
- [ ] **TimePicker** `M3 基础` — Dial（表盘）与 Input（输入）模式

---

## 6. 文本输入类（Text Inputs）

- [ ] **TextField** `M3 基础` — Filled / Outlined 文本框（浮动标签、前缀/后缀、错误与计数提示）

---

## 推荐推进优先级

1. **表单高频基础**：`Switch` → `Checkbox` → `RadioButton` → `TextField` → `Chip` → `Divider`
2. **反馈与浮层**：`Dialog` → `Tooltip` → `Snackbar` → `Badge` → `BottomSheet` / `SideSheet`
3. **M3E 特色操作**：`ButtonGroup` → `SplitButton` → `FAB` / `ExtendedFAB` / `FABMenu` → `Toolbar`
4. **导航与复合展示**：`Tabs` → `NavigationBar` → `NavigationRail` → `List (Expressive)` → `Search` → `DatePicker` / `TimePicker` → `Carousel`
