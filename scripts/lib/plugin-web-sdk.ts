import { dirname, join } from 'node:path';

// Resolve installed packages, never a source checkout or a fallback to mutable files.
export const pluginUiRoot = dirname(Bun.resolveSync('@tiktools/plugin-ui/package.json', import.meta.dir));
export const pluginUiSource = join(pluginUiRoot, 'src');
