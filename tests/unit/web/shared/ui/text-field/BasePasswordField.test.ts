import { mountWithPlugins } from '@/shared/lib/testing/mount.ts';
import { describe, expect, it } from 'vitest';
import BasePasswordField from '../../../../../../src/web/shared/ui/text-field/BasePasswordField.vue';

describe('BasePasswordField', () => {
  it('binds v-model and starts hidden', async () => {
    const wrapper = mountWithPlugins(BasePasswordField, {
      props: { modelValue: 's3cret', 'onUpdate:modelValue': (value: string) => wrapper.setProps({ modelValue: value }) },
    });
    const input = wrapper.get('input');
    expect(input.attributes('type')).toBe('password');
    expect(input.element.value).toBe('s3cret');
    await input.setValue('new-secret');
    expect(wrapper.props('modelValue')).toBe('new-secret');
    expect(wrapper.get('button[aria-label="Show value"]').attributes('aria-pressed')).toBe('false');
  });

  it('shows and hides the value when the eye button is pressed', async () => {
    const wrapper = mountWithPlugins(BasePasswordField, { props: { modelValue: 's3cret' } });
    const show = wrapper.get('button[aria-label="Show value"]');
    expect(show.attributes('aria-pressed')).toBe('false');
    await show.trigger('click');
    expect(wrapper.get('input').attributes('type')).toBe('text');
    const hide = wrapper.get('button[aria-label="Hide value"]');
    expect(hide.attributes('aria-pressed')).toBe('true');
    await hide.trigger('click');
    expect(wrapper.get('input').attributes('type')).toBe('password');
  });

  it('forwards id and aria attributes to the input and stays readonly when asked', () => {
    const wrapper = mountWithPlugins(BasePasswordField, {
      attrs: { id: 'overlay-source-url', 'aria-label': 'Source URL' },
      props: { modelValue: 'http://127.0.0.1/widgets/follow/#token=••••••••', readonly: true },
    });
    const input = wrapper.get('input');
    expect(input.attributes()).toMatchObject({ id: 'overlay-source-url', 'aria-label': 'Source URL' });
    expect(input.attributes('readonly')).toBeDefined();
  });
});
