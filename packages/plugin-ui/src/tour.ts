/** Dependency-free interactive guide engine for plugin webviews. It supports
 * asynchronous SPA transitions, hash redirects, modal targets, keyboard control,
 * interactive form steps and automatic input/select demonstrations while staying
 * inside the sandboxed document: the host application cannot cross that
 * boundary. Split into `tour/` by concern; this facade keeps the import path. */

export * from './tour/types.ts';
export { startTour } from './tour/start.ts';
