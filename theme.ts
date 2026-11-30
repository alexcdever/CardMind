// CardMind 设计令牌 —— TSX 侧唯一来源（lib/ 已随 Flutter 链整删）。
// 值迁移自 lib/ui/design_system/cardmind_theme.dart；theme_test.ts 把迁移前
// 对齐过的最终值固化为字面量基线，漂移即红。

/** 颜色令牌，对齐 CardMindTokens.light（10 个）。 */
export const colors = {
  paper: '#F9F9F8',
  ink: '#1A1A1A',
  mutedInk: '#666666',
  border: '#E2E2E0',
  accent: '#4A707A',
  accentHover: '#3E646E',
  surfaceLow: '#F3F4F3',
  surfaceRaised: '#FFFFFF',
  danger: '#A34F4F',
  /** 长时间未同步警告色（stale dot），只用于状态圆点。 */
  stale: '#B08D2E',
} as const;

/** 间距档位（px），对齐 CardMindSpacing（6 档）。 */
export const spacing = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 16,
  xl: 24,
  xxl: 32,
} as const;

/** 圆角档位（px），对齐 CardMindRadii（4 档）。 */
export const radii = {
  sm: 2,
  md: 4,
  lg: 6,
  xl: 8,
} as const;

/** 布局常量（px），对齐 CardMindLayout（5 个）。 */
export const layout = {
  desktopBreakpoint: 960,
  sidebarWidth: 240,
  listWidth: 360,
  editorMaxWidth: 768,
  mobileTouchTarget: 48,
} as const;

interface TypeToken {
  /** 字号 px */
  fontSize: number;
  /** 行高 px（Dart `height: a / b` 中的分子 a）；labelLarge 未设则为 undefined */
  lineHeight?: number;
  /** 字重；600 = FontWeight.w600，undefined = 默认字重 */
  fontWeight?: number;
}

/** 排版档位，对齐 CardMindTheme.light textTheme（4 档）+ caption（ui-unify-selection 新增：正文 -3 的辅文/计数档）。 */
export const typography = {
  headlineSmall: { fontSize: 24, lineHeight: 32, fontWeight: 600 },
  titleMedium: { fontSize: 18, lineHeight: 24, fontWeight: 600 },
  bodyMedium: { fontSize: 15, lineHeight: 22 },
  labelLarge: { fontSize: 14, fontWeight: 600 },
  caption: { fontSize: 12, fontWeight: 500 },
} as const satisfies Record<string, TypeToken>;

/** 字体回退链，对齐 fontFamilyFallback。 */
export const fontFamilyFallback = ['Source Han Sans CN'] as const;

/** 编辑器排版令牌（06 §2.5）：正文默认 15/24，移动窄屏 16/24。
 *  0.3.0 `Editor` 按 `fontSize`/`lineHeight` props 测量文本，所以字号必须从
 *  这里取、经 props 传入；`desktopBreakpoint` 用 layout 的 960。 */
export const editorTypography = {
  desktop: { fontSize: 15, lineHeight: 24 },
  mobile: { fontSize: 16, lineHeight: 24 },
} as const;
