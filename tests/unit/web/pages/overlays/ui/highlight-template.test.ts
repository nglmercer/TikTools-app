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

  it('highlights script bodies without mistaking strings for tags', () => {
    const source = '<script setup lang="ts">const label: string = "<div>{{ x }}</div>"; // note\nreturn 42;</script>';
    const tokens = tokenizeTemplate(source);
    expect(tokens).toContainEqual({ kind: 'tk-keyword', text: 'const' });
    expect(tokens).toContainEqual({ kind: 'tk-type', text: 'string' });
    expect(tokens).toContainEqual({ kind: 'tk-string', text: '"<div>{{ x }}</div>"' });
    expect(tokens).toContainEqual({ kind: 'tk-comment', text: '// note' });
    expect(tokens).toContainEqual({ kind: 'tk-number', text: '42' });
    // Markup inside the string is not tokenized as template tags.
    expect(tokens.filter((token) => token.kind === 'tk-tag').map((token) => token.text)).not.toContain('<div>');
    expect(tokens.map((token) => token.text).join('')).toBe(source);
  });

  it('coalesces adjacent plain script characters instead of emitting one node per character', () => {
    const source = '<script setup>const value = 1;\n  if (value) { console.log(value); }\n</script>';
    const tokens = tokenizeTemplate(source);
    expect(tokens.map((token) => token.text).join('')).toBe(source);
    for (let index = 1; index < tokens.length; index += 1) {
      expect(tokens[index - 1]?.kind !== null || tokens[index]?.kind !== null).toBe(true);
    }
    expect(tokens.length).toBeLessThan(source.length / 2);
  });

  it('terminates on the malformed intermediate tag produced while typing before a closing tag', () => {
    const source = '<template><p</template>';
    const tokens = tokenizeTemplate(source);
    expect(tokens.map((token) => token.text).join('')).toBe(source);
  });

  it('splits the error range out of its token', () => {
    const source = '<p>{{ badCall() }}</p>';
    const start = source.indexOf('badCall');
    const tokens = tokenizeTemplate(source, { start, end: start + 'badCall'.length });
    expect(tokens).toContainEqual({ kind: 'tk-error', text: 'badCall' });
    expect(tokens.filter((token) => token.kind === 'tk-interp').map((token) => token.text)).toEqual(['{{ ', '() }}']);
  });
});
