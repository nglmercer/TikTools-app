import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Vitest does not inject SFC styles into happy-dom, so assert the responsive
// style contract directly on the compiled recipe source instead of measuring layout.
const menuListStyles = readFileSync('src/web/shared/ui/menu/MenuList.css', 'utf8');

describe('MenuList responsive styles', () => {
  it('caps the popup to the viewport and scrolls overflowing entries', () => {
    expect(menuListStyles).toMatch(/\.menu-list\s*\{[^}]*max-width:\s*min\(360px,\s*calc\(100vw - 2rem\)\)/);
    expect(menuListStyles).toMatch(/\.menu-list\s*\{[^}]*max-height:/);
    expect(menuListStyles).toMatch(/\.menu-list\s*\{[^}]*overflow-y:\s*auto/);
  });

  it('wraps long labels instead of clipping them', () => {
    expect(menuListStyles).toMatch(/\.menu-list__label\s*\{[^}]*white-space:\s*normal/);
    // `break-word` only breaks overlong words at overflow; `anywhere` broke
    // labels eagerly letter-by-letter whenever a sibling squeezed the row.
    expect(menuListStyles).toMatch(/\.menu-list__label\s*\{[^}]*overflow-wrap:\s*break-word/);
    expect(menuListStyles).not.toMatch(/\.menu-list__item\s*\{[^}]*white-space:\s*nowrap/);
  });

  it('renders details on their own line so long paths never squeeze the label', () => {
    // Variable-picker paths are long shared-prefix strings; the detail line
    // truncates at the start so the discriminating tail stays visible.
    expect(menuListStyles).toMatch(/\.menu-list__text\s*\{[^}]*flex-direction:\s*column/);
    expect(menuListStyles).toMatch(/\.menu-list__detail\s*\{[^}]*direction:\s*rtl/);
    expect(menuListStyles).toMatch(/\.menu-list__detail\s*\{[^}]*text-overflow:\s*ellipsis/);
  });
});
