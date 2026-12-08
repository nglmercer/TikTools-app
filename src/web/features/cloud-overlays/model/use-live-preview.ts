import { onBeforeUnmount, ref, shallowRef } from 'vue';
import type { UiEvent } from '../../../../shared/messages.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';

export type LivePreviewStatus = 'idle' | 'live' | 'gap';

export interface LivePreviewSample {
  event: UiEvent;
  sticky: Record<string, string>;
  at: number;
}

/** Maps one feed event onto the sticky field names the OBS widget runtime uses. */
export function stickyFromEvent(event: UiEvent): Record<string, string> {
  const gift = event.giftDetails;
  return {
    'viewer.name': event.nickname ?? event.author,
    'viewer.handle': event.author,
    'gift.name': gift?.name ?? '',
    'gift.count': gift ? String(gift.count) : '',
    'gift.diamonds': gift ? String(gift.diamonds) : '',
    'chat.message': event.kind === 'chat' ? event.text : '',
    'points.total': event.points !== undefined ? String(event.points) : '',
  };
}

/**
 * Subscribes the editor to the app's own live event stream so a design can be
 * checked against real data. Preview only: it never re-publishes or stores the
 * events and it unsubscribes when the editor closes.
 */
export function useLivePreview() {
  const control = useControlClient();
  const enabled = ref(false);
  const status = ref<LivePreviewStatus>('idle');
  const latest = shallowRef<LivePreviewSample | null>(null);
  let offEvent: (() => void) | null = null;
  let offGap: (() => void) | null = null;

  function start(): void {
    if (offEvent) return;
    enabled.value = true;
    offEvent = control.onTopic<{ event: UiEvent }>('live.ui-event', (data) => {
      if (!data || typeof data !== 'object' || !data.event) return;
      latest.value = { event: data.event, sticky: stickyFromEvent(data.event), at: Date.now() };
      status.value = 'live';
    });
    offGap = control.onTopic('event.gap', () => {
      status.value = 'gap';
    });
  }

  function stop(): void {
    offEvent?.();
    offGap?.();
    offEvent = null;
    offGap = null;
    enabled.value = false;
    status.value = 'idle';
  }

  function set(next: boolean): void {
    if (next) start();
    else stop();
  }

  onBeforeUnmount(stop);

  return { enabled, status, latest, set, start, stop };
}
