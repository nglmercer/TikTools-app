import { enableAutoUnmount } from '@vue/test-utils';
import { afterEach, describe, expect, it } from 'vitest';
import { nextTick } from 'vue';
import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import TemplatePreview from '../../../../../../src/web/pages/overlays/ui/TemplatePreview.vue';

enableAutoUnmount(afterEach);

const GATEWAY_URL = 'http://127.0.0.1:17452/widgets/cloud-overlay/#doc=doc-1&demo=1';

function mountPreview() {
  return mountWithPlugins(TemplatePreview, {
    attachTo: document.body,
    props: {
      docId: 'doc-1',
      template: '<template><p>x</p></template>',
      css: '',
      behaviorType: 'alert',
      scripted: true,
      gatewayPreviewUrl: GATEWAY_URL,
    },
  });
}

async function dispatchResizeReport(
  iframe: HTMLIFrameElement,
  origin: string,
  height: number,
): Promise<void> {
  const report = new MessageEvent('message', {
    data: { type: 'tiktools:widget-resize', height },
    origin,
  });
  Object.defineProperty(report, 'source', { value: iframe.contentWindow });
  window.dispatchEvent(report);
  await nextTick();
}

describe('TemplatePreview scripted iframe', () => {
  it('sizes the frame from validated gateway resize reports', async () => {
    const wrapper = mountPreview();
    const frame = wrapper.get<HTMLIFrameElement>('iframe');
    expect(frame.attributes('scrolling')).toBe('no');
    expect(frame.element.style.height).toBe('96px');
    await dispatchResizeReport(frame.element, 'http://127.0.0.1:17452', 321);
    // Reported height plus the 8px animation slack.
    expect(frame.element.style.height).toBe('329px');
  });

  it('ignores resize reports from other origins', async () => {
    const wrapper = mountPreview();
    const frame = wrapper.get<HTMLIFrameElement>('iframe');
    await dispatchResizeReport(frame.element, 'https://evil.example', 321);
    expect(frame.element.style.height).toBe('96px');
  });
});
