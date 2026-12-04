import { ref } from 'vue';

export interface AppNotificationAction {
  id: string;
  label: string;
  run: () => void;
}

export interface AppNotification {
  id: number;
  message: string;
  tone: 'error' | 'warning' | 'info' | 'ok';
  actions: AppNotificationAction[];
}

/** Task-completion feedback lives here as toasts, not inline page banners:
 *  the updater, plugin progress and exports share one surface, and actions
 *  such as copy or open-folder travel with the message. */
export const appNotificationItems = ref<AppNotification[]>([]);

let serial = 0;
const SUCCESS_TIMEOUT_MS = 12000;
const MAX_VISIBLE = 3;

export function dismissAppNotification(id: number): void {
  appNotificationItems.value = appNotificationItems.value.filter((entry) => entry.id !== id);
}

export function notifyApp(input: {
  message: string;
  tone?: AppNotification['tone'];
  actions?: AppNotificationAction[];
}): number {
  serial += 1;
  const id = serial;
  const tone = input.tone ?? 'info';
  // Newest first; the tail drops off so a burst never covers the screen.
  appNotificationItems.value = [
    { id, message: input.message, tone, actions: input.actions ?? [] },
    ...appNotificationItems.value,
  ].slice(0, MAX_VISIBLE);
  if (tone === 'ok' || tone === 'info') {
    setTimeout(() => dismissAppNotification(id), SUCCESS_TIMEOUT_MS);
  }
  return id;
}

/** Runs one notification action and dismisses its toast. A throwing action
 *  keeps the toast visible so the failure is not silent. */
export function runAppNotificationAction(notification: AppNotification, actionId: string): void {
  const action = notification.actions.find((entry) => entry.id === actionId);
  if (!action) return;
  try {
    action.run();
    dismissAppNotification(notification.id);
  } catch {
    // The action itself reports through its own error channel.
  }
}
