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
- [x] **IconButton** `M3E 升级` — 4 样式、5 尺寸、按压形变、Toggle 切换态与 Narrow/Default/Wide 宽度变体（`src/components/button/`）
- [x] **ButtonGroup** `M3E 新增` — Standard（弹簧挤压联动）与 Connected（连接式，替代 SegmentedButton）（`src/components/button_group.rs`）
- [x] **SplitButton** `M3E 新增` — 主操作按钮 + 展开菜单图标按钮，5 档尺寸与图标旋转形变（`src/components/split_button.rs`）
- [x] **FAB（Floating Action Button）** `M3E 升级` — Small / Standard / Medium / Large（`src/components/fab.rs`）
- [x] **Extended FAB** `M3E 升级` — Small / Standard / Medium / Large，支持滚动折叠（`src/components/fab.rs`）
- [x] **FAB Menu** `M3E 新增` — 从 FAB 展开 2–6 个二级操作（替代 Speed Dial）（`src/components/fab.rs`）

---

## 2. 导航类（Navigation）

- [x] **AppBar（Top App Bar）** `M3E 升级` — Small / CenterAligned / Medium / Large 变体、Subtitle 副标题与滚动折叠动效（`src/components/app_bar.rs`）
- [x] **Navigation Drawer** `M3 基础` — Modal Drawer（`src/components/drawer.rs`）
- [x] **Sidebar / Navigation Rail** `M3E 升级` — `Sidebar` 与支持折叠/展开切换的 `NavigationRail`（`src/components/sidebar.rs`, `navigation_rail.rs`）
- [x] **Toolbar** `M3E 新增` — Floating Toolbar（水平/垂直悬浮）与 Docked Toolbar（停靠底部）（`src/components/toolbar.rs`）
- [x] **Navigation Bar** `M3E 升级` — 底部导航栏（支持垂直/水平项排布与弹簧指示器）（`src/components/navigation_bar.rs`）
- [x] **Tabs** `M3 基础` — Primary / Secondary 选项卡 + 弹簧滑动指示条（`src/components/tabs.rs`）
- [x] **Search** `M3 基础` — `SearchBar` + `SearchView`（`src/components/search.rs`）

---

## 3. 反馈与提示类（Communication）

- [x] **LoadingIndicator & ContainedLoadingIndicator** `M3E 新增` — 多边形形变加载指示器（`src/components/loading_indicator.rs`）
- [x] **ProgressIndicator（Linear & Circular）** `M3E 升级` — Determinate / Indeterminate + Wavy 波浪变体（`src/components/progress_indicator.rs`）
- [x] **Badge** `M3 基础` — Small（圆点）与 Large（数字徽标）（`src/components/badge.rs`）
- [x] **Snackbar** `M3 基础` — 底部短暂提示条（支持操作按钮、关闭按钮与自动消失）（`src/components/snackbar.rs`）
- [x] **Tooltip** `M3 基础` — Plain（纯文本）与 Rich（标题+正文+操作）（`src/components/tooltip.rs`）

---

## 4. 容器与展示类（Containment）

- [x] **Card** `M3 基础` — Filled / Elevated / Outlined（`src/components/card.rs`）
- [x] **List（Expressive）** `M3E 升级` — 标准列表项 + Segmented 分段圆角卡片样式（`src/components/list.rs`）
- [x] **Dialog** `M3 基础` — Basic Dialog 与 Full-screen Dialog（`src/components/dialog.rs`）
- [x] **Bottom Sheet** `M3 基础` — Standard / Modal 底部抽屉 + 弹簧动效（`src/components/sheet.rs`）
- [x] **Side Sheet** `M3 基础` — Standard / Modal 右侧详情面板（`src/components/sheet.rs`）
- [x] **Carousel** `M3 基础` — Multi-browse / Uncontained / Hero / Full-screen（`src/components/carousel.rs`）
- [x] **Divider** `M3 基础` — Horizontal / Vertical（Full-width / Inset / Middle-inset）（`src/components/divider.rs`）

---

## 5. 选择类（Selection）

- [x] **Slider** `M3E 升级` — 5 档尺寸、Wavy 播放条、刻度、区间、垂直、数值气泡、弹簧跳跃（`src/components/slider.rs`）
- [x] **Menu（Popup Menu）** `M3E 升级` — `Menu` / `MenuItem` / `MenuDivider` / `Submenu` / `ContextMenu`（`src/components/menu.rs`）
- [x] **Switch** `M3 基础` — 拨动开关（支持手柄内嵌图标与弹簧形变）（`src/components/switch.rs`）
- [x] **Checkbox** `M3 基础` — 选中 / 未选 / 半选（Indeterminate）与错误态（`src/components/checkbox.rs`）
- [x] **RadioButton** `M3 基础` — 单选按钮与 `RadioGroup`（`src/components/radio.rs`）
- [x] **Chip** `M3 基础` — Assist / Filter / Input / Suggestion（`src/components/chip.rs`）
- [x] **DatePicker** `M3 基础` — 日期与日期范围选择器（`src/components/pickers.rs`）
- [x] **TimePicker** `M3 基础` — Dial（表盘）与 Input（输入）模式（`src/components/pickers.rs`）

---

## 6. 文本输入类（Text Inputs）

- [x] **TextField** `M3 基础` — Filled / Outlined 文本框（标签、前缀/后缀、错误与计数提示）（`src/components/text_field.rs`）

---

## 推荐推进优先级

1. **表单高频基础**：`Switch` → `Checkbox` → `RadioButton` → `TextField` → `Chip` → `Divider`
2. **反馈与浮层**：`Dialog` → `Tooltip` → `Snackbar` → `Badge` → `BottomSheet` / `SideSheet`
3. **M3E 特色操作**：`ButtonGroup` → `SplitButton` → `FAB` / `ExtendedFAB` / `FABMenu` → `Toolbar`
4. **导航与复合展示**：`Tabs` → `NavigationBar` → `NavigationRail` → `List (Expressive)` → `Search` → `DatePicker` / `TimePicker` → `Carousel`
