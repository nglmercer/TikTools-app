/** Guides and tours announced by plugin webview frames. */

import type { PluginWebviewHost } from './host.ts';

export interface PluginGuideAnnouncement {
  id: string;
  title: string;
  description: string;
  steps: number;
}

/** Guides announced by webview plugin frames, keyed by plugin id. The frame
 * re-announces when the host locale changes, so entries always carry copy in
 * the current language. Module-level because frames come and go while the
 * catalog reads at any time. */
const announcedGuides = new Map<string, PluginGuideAnnouncement[]>();
const guideListeners = new Set<() => void>();

export function pluginGuides(pluginId: string): readonly PluginGuideAnnouncement[] {
  return announcedGuides.get(pluginId) ?? [];
}

export function allPluginGuides(): ReadonlyMap<string, PluginGuideAnnouncement[]> {
  return announcedGuides;
}

export function watchPluginGuides(listener: () => void): () => void {
  guideListeners.add(listener);
  return () => guideListeners.delete(listener);
}

export function announceGuides(pluginId: string, guides: PluginGuideAnnouncement[]): void {
  announcedGuides.set(pluginId, guides);
  for (const listener of [...guideListeners]) listener();
}

/** Tour starts requested while the frame is absent or not ready yet. The
 * announce acts as the frame-ready signal: registration flushes the pending
 * start through the announcing host. */
const pendingTourStarts = new Map<string, string>();
const liveGuideHosts = new Map<string, PluginWebviewHost>();

/** Ask a plugin webview to run one of its announced tours. When the frame is
 * already live the event is pushed immediately; otherwise the request waits
 * for the next guide announcement. The caller navigates to the plugin page. */
export function requestPluginTour(pluginId: string, tourId: string): void {
  pendingTourStarts.set(pluginId, tourId);
  flushTourStart(pluginId);
}

export function flushTourStart(pluginId: string): void {
  const tourId = pendingTourStarts.get(pluginId);
  const host = liveGuideHosts.get(pluginId);
  if (!tourId || !host) return;
  pendingTourStarts.delete(pluginId);
  host.pushEvent('host.tour-start', tourId);
}

export function registerLiveGuideHost(pluginId: string, host: PluginWebviewHost): void {
  liveGuideHosts.set(pluginId, host);
}

export function unregisterLiveGuideHost(pluginId: string, host: PluginWebviewHost): void {
  if (liveGuideHosts.get(pluginId) === host) liveGuideHosts.delete(pluginId);
}
