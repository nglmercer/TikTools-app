const paths = {
    play: '<polygon points="5 3 19 12 5 21 5 3" fill="currentColor" stroke="none"/>',
    pause: '<rect x="5" y="4" width="4" height="16" fill="currentColor" stroke="none"/><rect x="15" y="4" width="4" height="16" fill="currentColor" stroke="none"/>',
    stop: '<rect x="5" y="5" width="14" height="14" rx="2" fill="currentColor" stroke="none"/>',
    upload: '<path d="M12 16V4m0 0 4 4m-4-4-4 4"/><path d="M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/>',
    trash: '<path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2m3 0-1 13a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1L6 7"/>',
    check: '<path d="m4 12 5 5L20 6"/>',
    spinner: '<path d="M12 3a9 9 0 1 0 9 9"/>',
    guide: '<circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 1 1 3.4 2.3c-.8.3-.9 1-.9 1.7"/><circle cx="12" cy="17" r="0.5" fill="currentColor"/>',
    speaker: '<path d="M11 5 6 9H3v6h3l5 4V5Z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/>',
    mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>',
    stethoscope: '<path d="M5 3v6a5 5 0 0 0 10 0V3M5 3H3m2 0h2m6 0h2m-2 0h2M10 14v2a5 5 0 0 0 10 0v-1"/><circle cx="20" cy="12" r="2"/>',
    engine: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2M19 5l-2 2M7 17l-2 2"/>',
};
/** Inline SVG icons, stroke-based, inheriting currentColor. No icon font or
 * CDN: the CSP is connect-src none, so icons ship inside the bundle. */
export function icon(name, size = 14) {
    const glyph = Object.hasOwn(paths, name) ? paths[name] : undefined;
    const dimension = Number.isFinite(size) && size > 0 ? size : 14;
    const classes = glyph ? `icon icon--${name}${name === 'spinner' ? ' icon--spin' : ''}` : 'icon';
    return `<svg width="${dimension}" height="${dimension}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="${classes}">${glyph ?? ''}</svg>`;
}
