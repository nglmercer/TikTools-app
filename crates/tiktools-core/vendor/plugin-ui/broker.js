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
export class PluginBroker {
    native;
    embedded;
    sequence = 0;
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
        window.removeEventListener('message', this.onMessage);
        for (const [, entry] of this.pending)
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
    post(method, params) {
        if (this.native)
            return this.callNative(method, params);
        if (!this.embedded) {
            return Promise.reject(new Error('native plugin broker is unavailable'));
        }
        this.sequence += 1;
        const id = `broker-${this.sequence}`;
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
            window.parent.postMessage(wire, '*');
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
    /// Delivers the current host locale once (asynchronously) and then every
    /// time the host frontend switches language, until the returned
    /// unsubscribe runs. Transports without change events still deliver the
    /// initial value, so callers can rely on exactly-one-or-more invocations.
    watchLocale(listener) {
        let active = true;
        void this.getLocale()
            .then((locale) => {
            if (active)
                listener(locale);
        })
            .catch(() => undefined);
        let unsubscribe = () => undefined;
        try {
            unsubscribe = this.subscribe(HOST_LOCALE_TOPIC, (data) => {
                if (typeof data === 'string')
                    listener(data);
            });
        }
        catch {
            // Transports without host-event support still deliver the initial value.
        }
        return () => {
            active = false;
            unsubscribe();
        };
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
        let active = true;
        void this.getTheme()
            .then((theme) => {
            if (active)
                listener(theme);
        })
            .catch(() => undefined);
        let unsubscribe = () => undefined;
        try {
            unsubscribe = this.subscribe(HOST_THEME_TOPIC, (data) => {
                if (typeof data === 'string')
                    listener(data);
            });
        }
        catch {
            // Transports without host-event support still deliver the initial value.
        }
        return () => {
            active = false;
            unsubscribe();
        };
    }
    subscribe(event, listener) {
        if (this.native) {
            return this.native.events.subscribe([event], (name, data) => {
                if (name === event)
                    listener(data);
            });
        }
        if (!this.embedded)
            return () => undefined;
        let watchers = this.listeners.get(event);
        if (!watchers) {
            watchers = new Set();
            this.listeners.set(event, watchers);
            void this.post('events.subscribe', { topics: [event] }).catch(() => undefined);
        }
        watchers.add(listener);
        return () => {
            const current = this.listeners.get(event);
            if (!current)
                return;
            current.delete(listener);
            if (current.size === 0) {
                this.listeners.delete(event);
                void this.post('events.unsubscribe', { topics: [event] }).catch(() => undefined);
            }
        };
    }
}
export function createBrokerClient() {
    return new PluginBroker();
}
