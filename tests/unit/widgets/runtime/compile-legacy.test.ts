import { describe, expect, it } from 'vitest';
import { compileLegacyDocument } from '../../../../src/widgets/runtime/compile-legacy.ts';
import { presetDocument } from '../../../../src/widgets/runtime/presets.ts';
import { normalizeDesign } from '../../../../src/widgets/sdk/design.ts';

describe('compileLegacyDocument', () => {
  it('compiles a bare follow invocation into the preset alert document', () => {
    const document = compileLegacyDocument('follow', '', {});
    expect(document.version).toBe(2);
    expect(document.kind).toBe('follow');
    expect(document.behavior).toEqual({ type: 'alert', event: 'follow', visibleMs: 4000 });
    expect(document.style.accent).toBe('#22c55e');
    // Preset elements: avatar plus the three default text lines in order.
    expect(document.elements.map((element) => element.id)).toEqual([
      'avatar',
      'field:name',
      'field:handle',
      'field:message',
    ]);
  });

  it('applies the duration query param to the alert behavior', () => {
    const document = compileLegacyDocument('subscribe', '?duration=9000', {});
    expect(document.behavior).toEqual({ type: 'alert', event: 'subscribe', visibleMs: 9000 });
  });

  it('removes the handle line when handle=false', () => {
    const document = compileLegacyDocument('follow', '?handle=false', {});
    expect(document.elements.some((element) => element.id === 'field:handle')).toBe(false);
  });

  it('legacy enter/exit params override design motion', () => {
    const document = compileLegacyDocument('follow', '?enter=120&exit=250', {});
    expect(document.style.motion?.enterMs).toBe(120);
    expect(document.style.motion?.exitMs).toBe(250);
  });

  it('design motion survives when no legacy timing params exist', () => {
    const design = normalizeDesign({ motion: { preset: 'pop', enterMs: 600 } });
    const document = compileLegacyDocument('follow', '', design);
    expect(document.style.motion?.preset).toBe('pop');
    expect(document.style.motion?.enterMs).toBe(600);
    // Unspecified motion tokens keep preset defaults.
    expect(document.style.motion?.exitMs).toBe(400);
    expect(document.style.motion?.easing).toBe('spring');
  });

  it('compiles gift params into the combo behavior and display toggles into elements', () => {
    const document = compileLegacyDocument('gift', '?duration=8000&comboTimeout=1500&minDiamonds=10&image=false&count=false', {});
    expect(document.behavior).toEqual({
      type: 'gift-combo',
      visibleMs: 8000,
      comboTimeoutMs: 1500,
      minDiamonds: 10,
    });
    expect(document.elements.some((element) => element.type === 'art')).toBe(false);
    expect(document.elements.some((element) => element.id === 'field:count')).toBe(false);
    expect(document.elements.some((element) => element.id === 'field:diamonds')).toBe(true);
  });

  it('compiles chat limit and avatar toggle', () => {
    const document = compileLegacyDocument('chat', '?limit=5&avatars=false', {});
    expect(document.behavior).toEqual({ type: 'chat-list', limit: 5 });
    expect(document.elements.some((element) => element.type === 'avatar')).toBe(false);
    expect(document.layout).toEqual({ mode: 'card', anchor: 'bottom' });
  });

  it('compiles likes limit into the leaderboard behavior', () => {
    const document = compileLegacyDocument('likes', '?limit=3', {});
    expect(document.behavior).toEqual({ type: 'leaderboard', limit: 3 });
  });

  it('compiles ranking chart options', () => {
    const document = compileLegacyDocument('ranking', '?rankingId=abc&visualization=pie&showLegend=false&showPercentages=true', {});
    expect(document.behavior).toEqual({
      type: 'ranking',
      rankingId: 'abc',
      visualization: 'pie',
      showLabels: true,
      showPercentages: true,
      showLegend: false,
    });
  });

  it('compiles roulette visualization into a reveal behavior', () => {
    const document = compileLegacyDocument('ranking', '?rankingId=abc&visualization=roulette&competitionId=comp1', {});
    expect(document.behavior).toEqual({ type: 'reveal', rankingId: 'abc', competitionId: 'comp1' });
  });

  it('bakes per-field text overrides into elements', () => {
    const design = normalizeDesign({ text: { message: 'acaba de seguirte!' } });
    const document = compileLegacyDocument('follow', '', design);
    const message = document.elements.find((element) => element.id === 'field:message');
    expect(message?.type === 'text' && message.text).toBe('acaba de seguirte!');
  });

  it('hiddenText removes the matching elements', () => {
    const design = normalizeDesign({ hiddenText: ['handle'] });
    const document = compileLegacyDocument('follow', '', design);
    expect(document.elements.some((element) => element.id === 'field:handle')).toBe(false);
  });

  it('textOrder reorders text elements', () => {
    const design = normalizeDesign({ textOrder: ['message', 'name'] });
    const document = compileLegacyDocument('follow', '', design);
    const ids = document.elements.filter((element) => element.type === 'text').map((element) => element.id);
    expect(ids.indexOf('field:message')).toBeLessThan(ids.indexOf('field:name'));
  });

  it('custom layers replace the preset element list', () => {
    const design = normalizeDesign({
      layers: [
        { id: 'custom', kind: 'text', name: 'Custom', text: 'Hola {{name}}', fontSize: 30 },
        { id: 'avatar', kind: 'avatar', name: 'Avatar', placement: 'right' },
      ],
    });
    const document = compileLegacyDocument('follow', '', design);
    expect(document.elements.map((element) => element.id)).toEqual(['custom', 'avatar']);
    const custom = document.elements[0];
    expect(custom?.type === 'text' && custom.text).toBe('Hola {{name}}');
    expect(custom?.type === 'text' && custom.fontSize).toBe(30);
  });

  it('style tokens merge over the preset without losing nested groups', () => {
    const design = normalizeDesign({ accent: '#ff0000', avatar: { size: 80 } });
    const document = compileLegacyDocument('gift', '', design);
    expect(document.style.accent).toBe('#ff0000');
    expect(document.style.avatar?.size).toBe(80);
    // Preset gift width survives a partial design.
    expect(document.style.width).toBe(500);
  });

  it('presetDocument deep-copies so compilation never mutates the preset', () => {
    const first = presetDocument('follow');
    first.elements.pop();
    const second = presetDocument('follow');
    expect(second.elements.length).toBeGreaterThan(first.elements.length);
  });
});
