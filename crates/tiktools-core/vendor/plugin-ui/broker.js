export { createElement } from "./jsx-runtime.js";
export const BROKER_API_VERSION = 1;
/** Host-emitted event topics: subscribe to be notified when the host
 * frontend locale or theme changes. The event data is the new value. */
export const HOST_LOCALE_TOPIC = 'host.locale';
export const HOST_THEME_TOPIC = 'host.theme';
/** Host-emitted topic carrying a tour id the host catalog asked the plugin
 * to run. Subscribe before announcing guides so no start is ever lost. */
export const HOST_TOUR_START_TOPIC = 'host.tour-start';
function nativeApi() {
    const candidate = window.tiktools;
    if (!candidate || typeof candidate !== 'object')
        return undefined;
    if (!candidate.settings ||
        !candidate.actions ||
        !candidate.options ||
        !candidate.events ||
        !candidate.host) {
        return undefined;
    }
    return candidate;
}
const PACKAGED_HOST_ORIGINS = new Set([
    'tiktools://app',
    'http://tiktools.app',
    'http://tiktools.localhost',
]);
function isLoopbackHostOrigin(origin) {
    try {
        const url = new URL(origin);
        return url.protocol === 'http:' && (url.hostname === '127.0.0.1' || url.hostname === 'localhost');
    }
    catch {
        return false;
    }
}
function isFirstPartyHostOrigin(origin) {
    return PACKAGED_HOST_ORIGINS.has(origin) || isLoopbackHostOrigin(origin);
}
// The iframe host applies subscriptions per frame, not per client. Share
// counts and request IDs across clients from this SDK module.
const iframeTopics = new WeakMap();
const instancePrefix = globalThis.crypto?.randomUUID?.() ?? Math.random().toString(36).slice(2);
let requestSequence = 0;
export class PluginBroker {
    native;
    embedded;
    disposed = false;
    subscriptions = new Set();
    pending = new Map();
    listeners = new Map();
    onMessage = (event) => {
        // The broker accepts only the parent window. The sender must either share
        // the frame URL's origin (legacy/same-origin embeddings) or be one of the
        // first-party shell origins allowed to frame plugin pages: packaged shell
        // origins and loopback desktop dev servers. Sandboxed plugin frames have
        // an opaque origin themselves, so comparing only with the frame origin
        // rejects every response from a loopback dev host.
        if (event.source !== window.parent)
            return;
        const frameUrl = window.location?.href;
        const frameOrigin = frameUrl ? new URL(frameUrl).origin : 'null';
        if (event.origin !== frameOrigin && !isFirstPartyHostOrigin(event.origin))
            return;
        this.handleMessage(event.data);
    };
    constructor() {
        this.native = nativeApi();
        this.embedded = window.parent !== window;
        if (this.transport() === 'iframe')
            window.addEventListener('message', this.onMessage);
    }
    dispose() {
        if (this.disposed)
            return;
        this.disposed = true;
        for (const cleanup of this.subscriptions) {
            try {
                cleanup();
            }
            catch {
                // A failing host cleanup must not prevent the remaining teardown.
            }
        }
        window.removeEventListener('message', this.onMessage);
        for (const entry of this.pending.values())
            entry.reject(new Error('broker disposed'));
        this.pending.clear();
        this.listeners.clear();
    }
    usesNativeTransport() {
        return this.native !== undefined;
    }
    transport() {
        if (this.native)
            return 'native';
        if (this.embedded)
            return 'iframe';
        return 'unavailable';
    }
    handleMessage(data) {
        if (!data || typeof data !== 'object' || Array.isArray(data))
            return;
        const envelope = data;
        if (envelope.apiVersion !== BROKER_API_VERSION)
            return;
        if (typeof envelope.event === 'string') {
            const watchers = this.listeners.get(envelope.event);
            if (watchers) {
                for (const listener of [...watchers])
                    listener(envelope.data);
            }
            return;
        }
        if (typeof envelope.id !== 'string')
            return;
        const entry = this.pending.get(envelope.id);
        if (!entry)
            return;
        this.pending.delete(envelope.id);
        if (envelope.ok === true)
            entry.resolve(envelope.result);
        else
            entry.reject(new Error(typeof envelope.error === 'string' ? envelope.error : 'broker error'));
    }
    post(method, params, allowDisposal = false) {
        if (this.disposed && !allowDisposal)
            return Promise.reject(new Error('broker disposed'));
        if (this.native)
            return this.callNative(method, params);
        if (!this.embedded) {
            return Promise.reject(new Error('native plugin broker is unavailable'));
        }
        const id = `broker-${instancePrefix}-${++requestSequence}`;
        const request = { apiVersion: BROKER_API_VERSION, id, method, params };
        return new Promise((resolve, reject) => {
            this.pending.set(id, { resolve, reject });
            let wire;
            try {
                wire = JSON.parse(JSON.stringify(request));
            }
            catch {
                this.pending.delete(id);
                reject(new Error('broker request is not serializable'));
                return;
            }
            try {
                window.parent.postMessage(wire, '*');
            }
            catch (error) {
                this.pending.delete(id);
                reject(error);
            }
        });
    }
    callNative(method, params) {
        const native = this.native;
        if (!native)
            return Promise.reject(new Error('no native broker'));
        switch (method) {
            case 'settings.get':
                return native.settings.get();
            case 'settings.set':
                return native.settings.set((params.values ?? {}));
            case 'actions.execute':
                return native.actions.execute(String(params.action ?? ''), (params.config ?? {}));
            case 'options.get':
                return native.options.get(String(params.source ?? ''), params.refresh === true, params.context);
            case 'host.locale':
                return native.host.locale();
            case 'host.theme':
                return native.host.theme();
            case 'media.pick': {
                if (!native.media || typeof native.media.pick !== 'function') {
                    return Promise.reject(new Error('native media picker is unavailable'));
                }
                return native.media.pick(params);
            }
            case 'events.subscribe':
            case 'events.unsubscribe':
                return Promise.reject(new Error(`${method} uses subscribe(), not post()`));
            case 'guides.announce':
                return Promise.reject(new Error('native guide catalog is unavailable'));
        }
    }
    async getSettings() {
        return (await this.post('settings.get', {}));
    }
    async setSettings(values) {
        return (await this.post('settings.set', { values }));
    }
    async executeAction(action, config) {
        return (await this.post('actions.execute', { action, config }));
    }
    async getOptions(source, refresh = false, context) {
        const result = (await this.post('options.get', { source, refresh, context }));
        if (result.error)
            throw new Error(result.error);
        return {
            options: Array.isArray(result.options) ? result.options : [],
            selected: typeof result.selected === 'string' ? result.selected : null,
        };
    }
    /// Opens the host-native media picker and resolves with the selection
    /// (`{ selection: MediaPickResult | null }` on the wire). Null means the
    /// user cancelled; desktop hosts without a picker reject with
    /// `capability_unavailable`. The dialog itself is the consent boundary:
    /// the plugin only ever receives the path the user explicitly chose.
    async pickMedia(options = {}) {
        const result = (await this.post('media.pick', { ...options }));
        if (result && typeof result === 'object' && 'selection' in result) {
            return result.selection ?? null;
        }
        return result ?? null;
    }
    async getLocale() {
        return String(await this.post('host.locale', {}));
    }
    async getTheme() {
        return String(await this.post('host.theme', {}));
    }
    /// Delivers the current locale unless a newer host change arrives first,
    /// then forwards changes until unsubscribe or disposal.
    watchLocale(listener) {
        return this.watchHostValue(HOST_LOCALE_TOPIC, () => this.getLocale(), listener);
    }
    /// Registers this plugin's interactive tours with the host, so they appear
    /// in the host tutorial catalog. Copy should be in the host's current
    /// locale; call again when the locale changes (watchLocale makes this
    /// easy). Fire-and-forget: failures mean an older host without the catalog
    /// integration, which is fine.
    announceGuides(guides) {
        void this.post('guides.announce', { guides }).catch(() => undefined);
    }
    /// Subscribes to host tour-start requests. The listener receives the tour
    /// id to run; pair with announceGuides so the catalog can launch them.
    onTourStart(listener) {
        try {
            return this.subscribe(HOST_TOUR_START_TOPIC, (data) => {
                if (typeof data === 'string')
                    listener(data);
            });
        }
        catch {
            return () => undefined;
        }
    }
    /// Same contract as watchLocale for the host theme (`dark`/`light`).
    watchTheme(listener) {
        return this.watchHostValue(HOST_THEME_TOPIC, () => this.getTheme(), listener);
    }
    watchHostValue(topic, read, listener) {
        let active = true;
        let receivedChange = false;
        let unsubscribe = () => undefined;
        try {
            unsubscribe = this.subscribe(topic, (data) => {
                if (typeof data !== 'string')
                    return;
                receivedChange = true;
                listener(data);
            });
        }
        catch {
            // Transports without host-event support still deliver the initial value.
        }
        void read()
            .then((value) => {
            if (active && !this.disposed && !receivedChange)
                listener(value);
        })
            .catch(() => undefined);
        return () => {
            active = false;
            unsubscribe();
        };
    }
    subscribe(event, listener) {
        if (this.disposed || this.transport() === 'unavailable')
            return () => undefined;
        let active = true;
        const notify = (data) => {
            if (active)
                listener(data);
        };
        let unsubscribe;
        if (this.native) {
            unsubscribe = this.native.events.subscribe([event], (name, data) => {
                if (name === event)
                    notify(data);
            });
        }
        else {
            unsubscribe = this.subscribeFrame(event, notify);
        }
        const cleanup = () => {
            if (!active)
                return;
            active = false;
            this.subscriptions.delete(cleanup);
            unsubscribe();
        };
        this.subscriptions.add(cleanup);
        // A synchronous host notification may have disposed this client.
        if (this.disposed)
            cleanup();
        return cleanup;
    }
    subscribeFrame(event, listener) {
        let watchers = this.listeners.get(event);
        if (!watchers) {
            watchers = new Set();
            this.listeners.set(event, watchers);
        }
        watchers.add(listener);
        let topics = iframeTopics.get(window);
        if (!topics) {
            topics = new Map();
            iframeTopics.set(window, topics);
        }
        const previous = topics.get(event) ?? 0;
        topics.set(event, previous + 1);
        if (previous === 0)
            void this.post('events.subscribe', { topics: [event] }).catch(() => undefined);
        const frameTopics = topics;
        const frameWatchers = watchers;
        return () => {
            frameWatchers.delete(listener);
            if (frameWatchers.size === 0)
                this.listeners.delete(event);
            const count = frameTopics.get(event) ?? 0;
            if (count <= 1) {
                frameTopics.delete(event);
                void this.post('events.unsubscribe', { topics: [event] }, true).catch(() => undefined);
            }
            else {
                frameTopics.set(event, count - 1);
            }
        };
    }
}
export function createBrokerClient() {
    return new PluginBroker();
}
