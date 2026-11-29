import { describe, expect, it } from 'vitest';
import { describeDocument } from '@/entities/cloud-library/lib/document-detail.ts';

describe('describeDocument', () => {
  it('reads the title, event and action names of a template', () => {
    const detail = describeDocument({
      title: 'Gift alert',
      description: 'Thanks every gifter',
      event: { name: 'on-gift' },
      actions: [{ name: 'say' }, { name: '' }, { typeId: 'no-name' }, 'not an object'],
    });
    expect(detail).toEqual({
      title: 'Gift alert',
      description: 'Thanks every gifter',
      event: 'on-gift',
      names: ['say'],
      templates: [],
    });
  });

  it('falls back to the name and lists the template titles of a profile', () => {
    const detail = describeDocument({
      name: 'Starter profile',
      templates: [{ template: { title: 'Welcome' } }, { template: {} }, { template: null }, null],
    });
    expect(detail).toMatchObject({ title: 'Starter profile', templates: ['Welcome'], event: '', names: [] });
  });

  it('ignores fields of the wrong type instead of throwing', () => {
    const detail = describeDocument({ title: 4, event: 'on-gift', actions: 'say', templates: { template: {} } });
    expect(detail).toEqual({ title: '', description: '', event: '', names: [], templates: [] });
  });

  it('has nothing to describe when the document is not an object', () => {
    expect(describeDocument(null)).toBeNull();
    expect(describeDocument(['a'])).toBeNull();
    expect(describeDocument('text')).toBeNull();
  });
});
