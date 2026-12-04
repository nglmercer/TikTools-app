import { expect, test } from 'vitest';

import {
  appNotificationItems,
  dismissAppNotification,
  notifyApp,
  runAppNotificationAction,
} from '../../../../../src/web/app/model/app-notifications.ts';

test('notifications stack newest first and cap the visible queue', () => {
  appNotificationItems.value = [];
  for (let index = 0; index < 5; ++index) notifyApp({ message: `note ${index}`, tone: 'warning' });
  expect(appNotificationItems.value).toHaveLength(3);
  expect(appNotificationItems.value[0]?.message).toBe('note 4');
  appNotificationItems.value = [];
});

test('running an action invokes it and dismisses its toast', () => {
  appNotificationItems.value = [];
  let copied = '';
  const id = notifyApp({
    message: 'exported',
    tone: 'ok',
    actions: [{ id: 'copy', label: 'Copy', run: () => { copied = 'done'; } }],
  });
  const entry = appNotificationItems.value.find((item) => item.id === id);
  expect(entry).toBeDefined();
  if (!entry) return;
  runAppNotificationAction(entry, 'copy');
  expect(copied).toBe('done');
  expect(appNotificationItems.value.some((item) => item.id === id)).toBe(false);
  appNotificationItems.value = [];
});

test('a throwing action keeps the toast visible', () => {
  appNotificationItems.value = [];
  const id = notifyApp({
    message: 'fragile',
    tone: 'ok',
    actions: [{ id: 'break', label: 'Break', run: () => { throw new Error('nope'); } }],
  });
  const entry = appNotificationItems.value.find((item) => item.id === id);
  if (!entry) return;
  runAppNotificationAction(entry, 'break');
  expect(appNotificationItems.value.some((item) => item.id === id)).toBe(true);
  dismissAppNotification(id);
  expect(appNotificationItems.value).toHaveLength(0);
});
