import { describe, expect, it } from 'vitest';
import { tokenizeTemplate } from '../../../../../../src/web/pages/overlays/ui/highlight-template.ts';

describe('highlight-template', () => {
  it('classifies tags, attributes, directives and interpolations', () => {
    const tokens = tokenizeTemplate('<div class="flex" :style="expr">{{ name }}</div>');
    const kinds = tokens.map((token) => token.kind);
    expect(kinds).toContain('tk-tag');
    expect(kinds).toContain('tk-attr');
    expect(kinds).toContain('tk-dir');
    expect(kinds).toContain('tk-string');
    expect(kinds).toContain('tk-interp');
    expect(tokens.map((token) => token.text).join('')).toBe('<div class="flex" :style="expr">{{ name }}</div>');
  });

  it('marks comments and keeps plain text unstyled', () => {
    const tokens = tokenizeTemplate('hello <!-- note --> world');
    expect(tokens).toContainEqual({ kind: null, text: 'hello ' });
    expect(tokens).toContainEqual({ kind: 'tk-comment', text: '<!-- note -->' });
  });

  it('splits the error range out of its token', () => {
    const source = '<p>{{ badCall() }}</p>';
    const start = source.indexOf('badCall');
    const tokens = tokenizeTemplate(source, { start, end: start + 'badCall'.length });
    expect(tokens).toContainEqual({ kind: 'tk-error', text: 'badCall' });
    expect(tokens.filter((token) => token.kind === 'tk-interp').map((token) => token.text)).toEqual(['{{ ', '() }}']);
  });
});
