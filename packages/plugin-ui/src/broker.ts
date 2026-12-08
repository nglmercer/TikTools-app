export { createElement } from './jsx-runtime.ts';

export const BROKER_API_VERSION = 1;

/** Host-emitted event topics: subscribe to be notified when the host
 * frontend locale or theme changes. The event data is the new value. */
export const HOST_LOCALE_TOPIC = 'host.locale';
export const HOST_THEME_TOPIC = 'host.theme';
/** Host-emitted topic carrying a tour id the host catalog asked the plugin
 * to run. Subscribe before announcing guides so no start is ever lost. */
export const HOST_TOUR_START_TOPIC = 'host.tour-start';

export interface PluginGuideInfo {
  /** Stable slug matching the tour the frame runs, lowercase letters/digits/dashes. */
  id: string;
  /** Short title in the host's current locale (re-announce on locale changes). */
  title: string;
  description: string;
  steps: number;
}

export interface ActionOptionItem {
  value: string;
  label: string;
  disabled?: boolean;
}

export type BrokerMethod =
  | 'settings.get'
  | 'settings.set'
  | 'actions.execute'
  | 'options.get'
  | 'events.subscribe'
  | 'events.unsubscribe'
  | 'media.pick'
  | 'host.locale'
  | 'host.theme'
  | 'guides.announce';

export interface BrokerRequest {
  apiVersion: number;
  id: string;
  method: BrokerMethod;
  params: Record<string, unknown>;
}

export type BrokerResponse =
  | { apiVersion: number; id: string; ok: true; result: unknown }
  | { apiVersion: number; id: string; ok: false; error: string };

export interface BrokerEvent {
  apiVersion: number;
  event: string;
  data: unknown;
}

export interface ActionOutcome {
  actionType: string;
  ok: boolean;
  summary: string;
  logs: string[];
  durationMs: number;
  error?: string | null;
}

export interface OptionsResult {
  options: ActionOptionItem[];
  selected: string | null;
}

export type Unsubscribe = () => void;
export interface MediaPickOptions {
  mode?: 'file' | 'directory';
  kind?: 'audio' | 'video' | 'image' | 'other';
  title?: string;
  initialDirectory?: string;
  extensions?: string[];
}

export interface MediaFileResult {
  referenceVersion: number;
  path: string;
  directory: string;
  name: string;
  extension: string;
  kind?: string;
  sizeBytes: number;
  modifiedAt?: number;
  mimeType?: string;
}

export type MediaPickResult =
  | { type: 'file'; file: MediaFileResult }
  | { type: 'directory'; directory: { referenceVersion: number; path: string; name: string } };

export interface NativeTikTools {
  settings: {
    get(): Promise<Record<string, unknown>>;
    set(values: Record<string, unknown>): Promise<Record<string, unknown>>;
  };
  actions: {
    execute(action: string, config: Record<string, unknown>): Promise<ActionOutcome>;
  };
  options: {
    get(source: string, refresh?: boolean, context?: Record<string, unknown>): Promise<OptionsResult>;
  };
  events: {
    subscribe(topics: string[], listener: (event: string, data: unknown) => void): Unsubscribe;
  };
  media?: {
    pick(options?: MediaPickOptions): Promise<unknown>;
  };
  host: {
    locale(): Promise<string>;
    theme(): Promise<string>;
  };
}

declare global {
  interface Window {
    /** Injected by the TikTools host into plugin pages; absent in iframes. */
    tiktools?: NativeTikTools;
  }
}

function nativeApi(): NativeTikTools | undefined {
  const candidate = window.tiktools;
  if (!candidate || typeof candidate !== 'object') return undefined;
  if (
    !candidate.settings ||
    !candidate.actions ||
    !candidate.options ||
    !candidate.events ||
    !candidate.host
  ) {
    return undefined;
  }
  return candidate;
}

const PACKAGED_HOST_ORIGINS = new Set([
  'tiktools://app',
  'http://tiktools.app',
  'http://tiktools.localhost',
]);

function isLoopbackHostOrigin(origin: string): boolean {
  try {
    const url = new URL(origin);
    return url.protocol === 'http:' && (url.hostname === '127.0.0.1' || url.hostname === 'localhost');
  } catch {
    return false;
  }
}

function isFirstPartyHostOrigin(origin: string): boolean {
  return PACKAGED_HOST_ORIGINS.has(origin) || isLoopbackHostOrigin(origin);
}

export type BrokerTransport = 'native' | 'iframe' | 'unavailable';
export class PluginBroker {
  private readonly native: NativeTikTools | undefined;
  private readonly embedded: boolean;
  private sequence = 0;
  private readonly pending = new Map<
    string,
    { resolve: (value: unknown) => void; reject: (error: Error) => void }
  >();
  private readonly listeners = new Map<string, Set<(data: unknown) => void>>();
  private readonly onMessage = (event: MessageEvent): void => {
    // The broker accepts only the parent window. The sender must either share
    // the frame URL's origin (legacy/same-origin embeddings) or be one of the
    // first-party shell origins allowed to frame plugin pages: packaged shell
    // origins and loopback desktop dev servers. Sandboxed plugin frames have
    // an opaque origin themselves, so comparing only with the frame origin
    // rejects every response from a loopback dev host.
    if (event.source !== window.parent) return;
    const frameUrl = window.location?.href;
    const frameOrigin = frameUrl ? new URL(frameUrl).origin : 'null';
    if (event.origin !== frameOrigin && !isFirstPartyHostOrigin(event.origin)) return;
    this.handleMessage(event.data);
  };

  constructor() {
    this.native = nativeApi();
    this.embedded = window.parent !== window;
    if (this.transport() === 'iframe') window.addEventListener('message', this.onMessage);
  }

  dispose(): void {
    window.removeEventListener('message', this.onMessage);
    for (const [, entry] of this.pending) entry.reject(new Error('broker disposed'));
    this.pending.clear();
    this.listeners.clear();
  }

  usesNativeTransport(): boolean {
    return this.native !== undefined;
  }

  transport(): BrokerTransport {
    if (this.native) return 'native';
    if (this.embedded) return 'iframe';
    return 'unavailable';
  }

  private handleMessage(data: unknown): void {
    if (!data || typeof data !== 'object' || Array.isArray(data)) return;
    const envelope = data as Record<string, unknown>;
    if (envelope.apiVersion !== BROKER_API_VERSION) return;
    if (typeof envelope.event === 'string') {
      const watchers = this.listeners.get(envelope.event);
      if (watchers) {
        for (const listener of [...watchers]) listener(envelope.data);
      }
      return;
    }
    if (typeof envelope.id !== 'string') return;
    const entry = this.pending.get(envelope.id);
    if (!entry) return;
    this.pending.delete(envelope.id);
    if (envelope.ok === true) entry.resolve(envelope.result);
    else entry.reject(new Error(typeof envelope.error === 'string' ? envelope.error : 'broker error'));
  }

  private post(method: BrokerMethod, params: Record<string, unknown>): Promise<unknown> {
    if (this.native) return this.callNative(method, params);
    if (!this.embedded) {
      return Promise.reject(new Error('native plugin broker is unavailable'));
    }
    this.sequence += 1;
    const id = `broker-${this.sequence}`;
    const request: BrokerRequest = { apiVersion: BROKER_API_VERSION, id, method, params };
    return new Promise<unknown>((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      let wire: BrokerRequest;
      try {
        wire = JSON.parse(JSON.stringify(request)) as BrokerRequest;
      } catch {
        this.pending.delete(id);
        reject(new Error('broker request is not serializable'));
        return;
      }
      window.parent.postMessage(wire, '*');
    });
  }

  private callNative(method: BrokerMethod, params: Record<string, unknown>): Promise<unknown> {
    const native = this.native;
    if (!native) return Promise.reject(new Error('no native broker'));
    switch (method) {
      case 'settings.get':
        return native.settings.get() as Promise<unknown>;
      case 'settings.set':
        return native.settings.set((params.values ?? {}) as Record<string, unknown>) as Promise<unknown>;
      case 'actions.execute':
        return native.actions.execute(
          String(params.action ?? ''),
          (params.config ?? {}) as Record<string, unknown>,
        ) as Promise<unknown>;
      case 'options.get':
        return native.options.get(
          String(params.source ?? ''),
          params.refresh === true,
          params.context as Record<string, unknown> | undefined,
        ) as Promise<unknown>;
      case 'host.locale':
        return native.host.locale() as Promise<unknown>;
      case 'host.theme':
        return native.host.theme() as Promise<unknown>;
      case 'media.pick': {
        if (!native.media || typeof native.media.pick !== 'function') {
          return Promise.reject(new Error('native media picker is unavailable'));
        }
        return native.media.pick(params as MediaPickOptions) as Promise<unknown>;
      }
      case 'events.subscribe':
      case 'events.unsubscribe':
        return Promise.reject(new Error(`${method} uses subscribe(), not post()`));
      case 'guides.announce':
        return Promise.reject(new Error('native guide catalog is unavailable'));
    }
  }

  async getSettings(): Promise<Record<string, unknown>> {
    return (await this.post('settings.get', {})) as Record<string, unknown>;
  }

  async setSettings(values: Record<string, unknown>): Promise<Record<string, unknown>> {
    return (await this.post('settings.set', { values })) as Record<string, unknown>;
  }

  async executeAction(action: string, config: Record<string, unknown>): Promise<ActionOutcome> {
    return (await this.post('actions.execute', { action, config })) as ActionOutcome;
  }

  async getOptions(source: string, refresh = false, context?: Record<string, unknown>): Promise<OptionsResult> {
    const result = (await this.post('options.get', { source, refresh, context })) as Partial<OptionsResult> & { error?: string };
    if (result.error) throw new Error(result.error);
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
  async pickMedia(options: MediaPickOptions = {}): Promise<MediaPickResult | null> {
    const result = (await this.post('media.pick', { ...options })) as { selection?: MediaPickResult | null } | MediaPickResult | null;
    if (result && typeof result === 'object' && 'selection' in result) {
      return (result as { selection?: MediaPickResult | null }).selection ?? null;
    }
    return (result as MediaPickResult | null) ?? null;
  }

  async getLocale(): Promise<string> {
    return String(await this.post('host.locale', {}));
  }

  async getTheme(): Promise<string> {
    return String(await this.post('host.theme', {}));
  }

  /// Delivers the current host locale once (asynchronously) and then every
  /// time the host frontend switches language, until the returned
  /// unsubscribe runs. Transports without change events still deliver the
  /// initial value, so callers can rely on exactly-one-or-more invocations.
  watchLocale(listener: (locale: string) => void): Unsubscribe {
    let active = true;
    void this.getLocale()
      .then((locale) => {
        if (active) listener(locale);
      })
      .catch(() => undefined);
    let unsubscribe: Unsubscribe = () => undefined;
    try {
      unsubscribe = this.subscribe(HOST_LOCALE_TOPIC, (data) => {
        if (typeof data === 'string') listener(data);
      });
    } catch {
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
  announceGuides(guides: PluginGuideInfo[]): void {
    void this.post('guides.announce', { guides }).catch(() => undefined);
  }

  /// Subscribes to host tour-start requests. The listener receives the tour
  /// id to run; pair with announceGuides so the catalog can launch them.
  onTourStart(listener: (tourId: string) => void): Unsubscribe {
    try {
      return this.subscribe(HOST_TOUR_START_TOPIC, (data) => {
        if (typeof data === 'string') listener(data);
      });
    } catch {
      return () => undefined;
    }
  }

  /// Same contract as watchLocale for the host theme (`dark`/`light`).
  watchTheme(listener: (theme: string) => void): Unsubscribe {
    let active = true;
    void this.getTheme()
      .then((theme) => {
        if (active) listener(theme);
      })
      .catch(() => undefined);
    let unsubscribe: Unsubscribe = () => undefined;
    try {
      unsubscribe = this.subscribe(HOST_THEME_TOPIC, (data) => {
        if (typeof data === 'string') listener(data);
      });
    } catch {
      // Transports without host-event support still deliver the initial value.
    }
    return () => {
      active = false;
      unsubscribe();
    };
  }
  subscribe(event: string, listener: (data: unknown) => void): Unsubscribe {
    if (this.native) {
      return this.native.events.subscribe([event], (name, data) => {
        if (name === event) listener(data);
      });
    }
    if (!this.embedded) return () => undefined;
    let watchers = this.listeners.get(event);
    if (!watchers) {
      watchers = new Set();
      this.listeners.set(event, watchers);
      void this.post('events.subscribe', { topics: [event] }).catch(() => undefined);
    }
    watchers.add(listener);
    return () => {
      const current = this.listeners.get(event);
      if (!current) return;
      current.delete(listener);
      if (current.size === 0) {
        this.listeners.delete(event);
        void this.post('events.unsubscribe', { topics: [event] }).catch(() => undefined);
      }
    };
  }
}

export function createBrokerClient(): PluginBroker {
  return new PluginBroker();
}
