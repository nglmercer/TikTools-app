import { startTour } from "./tour.js";
function info(guide) {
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
export function registerPluginGuide(broker, guide) {
    let tour = null;
    let disposed = false;
    let generation = 0;
    const stopHostListeners = [];
    function stop() {
        generation += 1;
        const previousTour = tour;
        tour = null;
        previousTour?.stop();
    }
    function start() {
        if (disposed)
            return;
        const nextGeneration = generation + 1;
        stop();
        if (generation !== nextGeneration)
            return;
        guide.beforeStart?.();
        if (generation !== nextGeneration)
            return;
        const steps = guide.steps();
        if (generation !== nextGeneration)
            return;
        const nextTour = startTour(steps, guide.labels, guide.options ?? {});
        if (generation !== nextGeneration) {
            nextTour.stop();
            return;
        }
        tour = nextTour;
        void nextTour.finished.then(() => {
            if (tour === nextTour)
                tour = null;
        });
    }
    function announce() {
        if (!disposed)
            broker.announceGuides([info(guide)]);
    }
    stopHostListeners.push(broker.onTourStart((tourId) => {
        if (tourId === guide.id)
            start();
    }));
    stopHostListeners.push(broker.watchLocale(() => announce()));
    announce();
    return {
        start,
        stop,
        active: () => tour?.active() ?? false,
        announce,
        dispose() {
            if (disposed)
                return;
            disposed = true;
            for (const cleanup of stopHostListeners.splice(0))
                cleanup();
            stop();
        },
    };
}
