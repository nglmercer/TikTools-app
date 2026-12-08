import { describe, expect, it } from 'vitest';
import { elementStyleCss, readElementStyle } from '../../../../src/shared/element-style.ts';

describe('element style', () => {
  it('normalizes the closed set', () => {
    expect(readElementStyle({ color: '#ff00aa', fontSize: 20, textAlign: 'center', shadow: true })).toEqual({
      color: '#ff00aa',
      fontSize: 20,
      textAlign: 'center',
      shadow: true,
    });
    expect(readElementStyle(undefined)).toEqual({});
  });

  it('refuses unknown keys, bad colors and out-of-range values', () => {
    expect(readElementStyle({ position: 'absolute' })).toBeNull();
    expect(readElementStyle({ color: 'red' })).toBeNull();
    expect(readElementStyle({ fontSize: 200 })).toBeNull();
    expect(readElementStyle({ textAlign: 'justify' })).toBeNull();
    expect(readElementStyle({ shadow: 'yes' })).toBeNull();
  });

  it('renders only allow-listed css', () => {
    expect(elementStyleCss({ color: '#fff000', fontSize: 12, fontFamily: 'mono', padding: 4 })).toMatchObject({
      color: '#fff000',
      fontSize: '12px',
      padding: '4px',
    });
    expect(elementStyleCss({ borderWidth: 2, borderColor: '#000000' })).toMatchObject({
      borderWidth: '2px',
      borderStyle: 'solid',
      borderColor: '#000000',
    });
    expect(elementStyleCss(undefined)).toEqual({});
  });
});
