// UI 统一选中态验收测试（ui-unify-selection 任务）：读文件断言，不跑构建。
//
// 断言面（对应 task.md 验收标准 1–4）：
//  ① DesktopSidebar 的「笔记」导航项复用 CardMindListItem，不再手写
//    borderLeftWidth:2 的导航块；当前页用 accent 色文字（trailing 数量）标识；
//  ② CardMindTag selected 态 = 2px 左 accent 竖条 + accent 文字 + surfaceLow
//    底，不再用 accent 全边框；
//  ③ 设备页 Panel 无边框无圆角；LocalInfoCard 不再是独立卡片（无 lg 圆角/
//    surfaceLow 底），行内 hairline 分隔；
//  ④ typography.caption 存在（12/500，无 lineHeight）；app 源码中无
//    `bodyMedium.fontSize - 3` 与 `fontWeight: "500"`/500 裸值。
import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { typography } from './theme.ts';

const here = path.dirname(fileURLToPath(import.meta.url));
const read = (name: string) => readFileSync(path.join(here, name), 'utf8');

describe('typography.caption（验收 4）', () => {
  it('存在且为 12px / 500', () => {
    const cap = (typography as Record<string, { fontSize: number; fontWeight?: number; lineHeight?: number }>).caption;
    assert.ok(cap !== undefined, 'typography.caption 不存在');
    assert.equal(cap.fontSize, 12);
    assert.equal(cap.fontWeight, 500);
    assert.equal(cap.lineHeight, undefined, 'caption 不应设 lineHeight');
  });
});

describe('DesktopSidebar 导航复用 CardMindListItem（验收 1）', () => {
  const src = read('note_list/desktop.tsx');

  it('不再手写 borderLeftWidth 导航块', () => {
    assert.equal(
      src.includes('borderLeftWidth'),
      false,
      'desktop.tsx 仍含手写 borderLeftWidth（应改用 CardMindListItem 的 selected 态）',
    );
  });

  it('「笔记」当前页用 CardMindListItem + accent 文字（trailing 数量）', () => {
    // 笔记导航项应为 CardMindListItem，trailing 含 accent 色数量文本。
    assert.match(
      src,
      /<CardMindListItem[\s\S]*?title="笔记"[\s\S]*?trailing=/,
      '「笔记」应为带 trailing 的 CardMindListItem',
    );
    // trailing 数量文字用 accent 标识「你在这」，不再是 mutedInk。
    assert.match(src, /colors\.accent[^;]*fontSize:\s*typography\.caption\.fontSize/,
      'trailing 数量应为 accent 色 + caption 字号');
  });

  it('侧栏计数不再用 bodyMedium.fontSize - 3', () => {
    assert.equal(
      src.includes('bodyMedium.fontSize - 3'),
      false,
      'desktop.tsx 仍含 fontSize - 3 裸值',
    );
  });
});

describe('CardMindTag selected 态（验收 2）', () => {
  const src = read('components/tag.tsx');

  it('selected 用 2px 左竖条（activeStripeWidth）而非 accent 全边框', () => {
    assert.match(src, /borderLeftWidth:\s*props\.selected\s*\?\s*activeStripeWidth/,
      'tag 应用 borderLeftWidth: props.selected ? activeStripeWidth : 0');
    assert.match(src, /borderLeftColor:\s*colors\.accent/,
      'tag 应有 borderLeftColor: colors.accent');
    assert.equal(
      src.includes('borderColor: props.selected'),
      false,
      'tag 不应再用 accent 边框表示选中',
    );
  });

  it('文字字重引用 caption 令牌，不再是裸 "500"', () => {
    assert.match(src, /fontWeight:\s*typography\.caption\.fontWeight/,
      'tag 文字字重应引用 typography.caption.fontWeight');
  });
});

describe('设备页 Panel 与 LocalInfoCard（验收 3）', () => {
  const src = read('devices_page/sections.tsx');

  it('Panel 无边框无圆角、surfaceRaised 底', () => {
    assert.match(src, /borderWidth:\s*0/, 'Panel 应 borderWidth: 0');
    assert.match(src, /borderRadius:\s*0/, 'Panel 应 borderRadius: 0');
    assert.match(src, /backgroundColor:\s*colors\.surfaceRaised/,
      'Panel 应为 surfaceRaised 底');
    assert.equal(
      src.includes('panel.card'),
      false,
      'Panel 不应再引用 panel.card（直接用 colors.surfaceRaised）',
    );
  });

  it('LocalInfoCard 不再是独立卡片（无 lg 圆角、无 surfaceLow 底块）', () => {
    // LocalInfoCard 区段（函数体到下一个 export）内不应出现卡片样式。
    const m = src.match(/export function LocalInfoCard[\s\S]*?(?=\nexport |\n\/\/ ─)/);
    assert.ok(m !== null, 'LocalInfoCard 函数未找到');
    const body = m[0];
    assert.equal(body.includes('borderRadius: radii.lg'), false,
      'LocalInfoCard 不应再有 lg 圆角');
    assert.equal(body.includes('backgroundColor: colors.surfaceLow'), false,
      'LocalInfoCard 不应再有 surfaceLow 底');
    assert.match(body, /borderBottomWidth:\s*1/,
      'LocalInfoCard 应有 hairline 底部分隔（与 SettingRow 一致）');
  });
});

describe('裸值清理（验收 4）', () => {
  const files = [
    'devices_page/pair_sheets.tsx',
    'devices_page/sections.tsx',
    'devices_page.tsx',
    'settings_page/sections.tsx',
    'settings_page.tsx',
    'trash_page.tsx',
    'components/sync_status.tsx',
    'components/tag.tsx',
    'note_list/desktop.tsx',
    'note_list/mobile.tsx',
    'note_list/note_row.tsx',
  ];
  for (const f of files) {
    it(`${f} 无 fontSize -3 / fontWeight "500"|500 裸值`, () => {
      const src = read(f);
      assert.equal(
        src.includes('bodyMedium.fontSize - 3'),
        false,
        `${f} 仍含 'bodyMedium.fontSize - 3'`,
      );
      assert.equal(/fontWeight:\s*["']?500["']?/.test(src), false,
        `${f} 仍含 fontWeight 500 裸值`);
    });
  }
});
