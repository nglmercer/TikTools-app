import type { PluginBroker, PluginGuideInfo, Unsubscribe } from './broker.ts';
import { startTour, type TourHandle, type TourOptions, type TourStep } from './tour.ts';

/** One interactive guide owned by a plugin webview. The steps stay inside the
 * isolated document; only the small catalog metadata crosses the broker. */
export interface PluginGuideDefinition {
  id: string;
  title: string;
  description: string;
  labels: { next: string; back: string; done: string; skip: string };
  steps: () => TourStep[];
  /** Runs immediately before each start, including host-catalog starts. */
  beforeStart?: () => void;
  options?: TourOptions;
}

export interface PluginGuideHandle {
  start(): void;
  stop(): void;
  active(): boolean;
  announce(): void;
  dispose(): void;
}

type GuideBroker = Pick<PluginBroker, 'announceGuides' | 'onTourStart' | 'watchLocale'>;

function info(guide: PluginGuideDefinition): PluginGuideInfo {
  return {
    id: guide.id,
    title: guide.title,
    description: guide.description,
    steps: guide.steps().length,
  };
}

/** Registers a sandboxed plugin tour with the host catalog and starts it when
 * the host asks. Re-announcement on locale changes is owned here so plugins do
 * not duplicate guide lifecycle glue. */
export function registerPluginGuide(broker: GuideBroker, guide: PluginGuideDefinition): PluginGuideHandle {
  let tour: TourHandle | null = null;
  const stopHostListeners: Unsubscribe[] = [];

  function start(): void {
    tour?.stop();
    guide.beforeStart?.();
    const nextTour = startTour(guide.steps(), guide.labels, guide.options ?? {});
    tour = nextTour;
    void nextTour.finished.then(() => {
      if (tour === nextTour) tour = null;
    });
  }

  function announce(): void {
    broker.announceGuides([info(guide)]);
  }

  stopHostListeners.push(broker.onTourStart((tourId) => {
    if (tourId === guide.id) start();
  }));
  stopHostListeners.push(broker.watchLocale(() => announce()));
  announce();

  return {
    start,
    stop() {
      tour?.stop();
      tour = null;
    },
    active: () => tour?.active() ?? false,
    announce,
    dispose() {
      for (const stop of stopHostListeners.splice(0)) stop();
      tour?.stop();
      tour = null;
    },
  };
}
