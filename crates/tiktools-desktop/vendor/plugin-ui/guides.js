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
    const stopHostListeners = [];
    function start() {
        tour?.stop();
        guide.beforeStart?.();
        const nextTour = startTour(guide.steps(), guide.labels, guide.options ?? {});
        tour = nextTour;
        void nextTour.finished.then(() => {
            if (tour === nextTour)
                tour = null;
        });
    }
    function announce() {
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
        stop() {
            tour?.stop();
            tour = null;
        },
        active: () => tour?.active() ?? false,
        announce,
        dispose() {
            for (const stop of stopHostListeners.splice(0))
                stop();
            tour?.stop();
            tour = null;
        },
    };
}
