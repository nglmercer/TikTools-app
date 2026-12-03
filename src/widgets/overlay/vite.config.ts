import { createWidgetViteConfig } from '../create-widget-vite-config.ts';

/** Unified overlay runtime bundle. The same output is staged at every
 * `/widgets/<kind>/` path; the runtime derives the kind from the URL. */
export default createWidgetViteConfig(import.meta.dirname, 'overlay');
