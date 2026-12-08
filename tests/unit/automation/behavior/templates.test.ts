import { describe, expect, test } from 'vitest';

import type { AutomationEvent } from '../../../../src/automation/types.ts';
import { EVENT_KIND } from '../../../shared/index.ts';
import { automationEvent } from '../../support/automation-event.ts';
import { readEventPath, renderJsonTemplate, renderTemplate } from '../../../../src/automation/behavior/templates.ts';

function chat(comment: string): AutomationEvent {
  return automationEvent({
    type: EVENT_KIND.tiktokChat,
    data: { comment, count: 3 },
    user: { uniqueId: 'viewer', nickname: 'Viewer', secUid: 'sec-viewer', userId: null, avatarUrl: null, isSubscriber: null, isModerator: null },
  });
}

describe('renderTemplate', () => {
  test('substitutes event paths and blanks missing ones', () => {
    expect(renderTemplate('{{user.uniqueId}}: {{data.comment}} {{data.missing}}', chat('hi'))).toBe('viewer: hi ');
  });

  test('does not resolve prototype members', () => {
    expect(readEventPath(chat('hi'), 'data.constructor')).toBeUndefined();
    expect(readEventPath(chat('hi'), 'data.__proto__')).toBeUndefined();
  });
});

describe('renderJsonTemplate', () => {
  test('escapes values inside string literals', () => {
    const value = renderJsonTemplate('{"text": "{{data.comment}}", "n": {{data.count}}}', chat('say "hi" \\ now\n'));
    expect(value).toEqual({ text: 'say "hi" \\ now\n', n: 3 });
  });

  test('renders once, so placeholders inside viewer text stay literal', () => {
    const value = renderJsonTemplate('{"text": "{{data.comment}}"}', chat('{{user.uniqueId}}'));
    expect(value).toEqual({ text: '{{user.uniqueId}}' });
  });

  test('tracks escaped quotes in the literal template', () => {
    const value = renderJsonTemplate('{"text": "a \\" {{data.comment}}"}', chat('"b"'));
    expect(value).toEqual({ text: 'a " "b"' });
  });

  test('rejects output that is not JSON', () => {
    expect(() => renderJsonTemplate('{"n": {{data.comment}}}', chat('oops'))).toThrow('Template did not produce valid JSON.');
  });
});

test('fallback chain uses the first resolved path', () => {
  const event = automationEvent({
    type: EVENT_KIND.tiktokChat,
    data: { comment: 'hola', language: { top: 'pt' } },
  });
  expect(renderTemplate("{{ data.language.top || 'es' }}", event)).toBe('pt');
});

test('fallback chain covers absent detection data with the literal default', () => {
  // No processor installed: the detection namespace is missing entirely and
  // the literal keeps the action speaking in a known language.
  const event = automationEvent({ type: EVENT_KIND.tiktokChat, data: { comment: 'hola' } });
  expect(renderTemplate("{{ event.intel.comment.language.top || 'es' }}", event)).toBe('es');
});

test('fallback chain skips empty strings and nulls', () => {
  const event = automationEvent({
    type: EVENT_KIND.tiktokChat,
    data: { nick: null, language: { top: '' } },
  });
  expect(renderTemplate("{{ data.nick || data.language.top || 'en' }}", event)).toBe('en');
});

test('fallback keeps pipes inside quoted literals', () => {
  const event = automationEvent({ type: EVENT_KIND.tiktokChat, data: {} });
  expect(renderTemplate("{{ data.missing || 'a||b' }}", event)).toBe('a||b');
});

test('unmatched expressions render empty as before', () => {
  const event = automationEvent({ type: EVENT_KIND.tiktokChat, data: {} });
  expect(renderTemplate('{{ data.missing }}', event)).toBe('');
});
