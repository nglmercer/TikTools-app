<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { PluginBroker, type ActionOutcome } from '@tiktools/plugin-ui';

type UnknownRecord = Record<string, unknown>;

type TwitchStatus = {
  phase: string;
  workerRunning: boolean;
  channel: string | null;
  message: string;
  reconnectAttempt: number;
  retryAfterMs: number | null;
  updatedAt: number | null;
  errorCode: string | null;
  errorMessage: string | null;
};

const broker = new PluginBroker();
const locale = ref('en');
const channel = ref('');
const busy = ref(false);
const saving = ref(false);
const error = ref<string | null>(null);
const notice = ref<string | null>(null);
const status = ref<TwitchStatus>({
  phase: 'stopped',
  workerRunning: false,
  channel: null,
  message: 'Stopped',
  reconnectAttempt: 0,
  retryAfterMs: null,
  updatedAt: null,
  errorCode: null,
  errorMessage: null,
});

const strings = {
  en: {
    eyebrow: 'Twitch live source',
    title: 'Twitch Live',
    lede: 'Read public Twitch chat through a supervised, anonymous IRC connection.',
    connection: 'Connection',
    channel: 'Twitch channel',
    channelHint: 'Login name only, without # or URL.',
    save: 'Save settings',
    saved: 'Channel saved.',
    connect: 'Connect',
    disconnect: 'Disconnect',
    connecting: 'Connecting…',
    invalid: 'Use 1–25 letters, numbers or underscores.',
    worker: 'Worker',
    attempts: 'Reconnect attempts',
    retry: 'Next retry',
    updated: 'Updated',
    never: 'Never',
    noChannel: 'No channel',
    running: 'Running',
    stoppedWord: 'Stopped',
    yes: 'Yes',
    no: 'No',
    readonly: 'Anonymous read-only access',
    readonlyCopy: 'No OAuth token is required for this reference connection. The plugin can receive public chat, subscription notifications and Bits.',
    canRead: 'Public chat and Cheers',
    canSubs: 'Subscription notifications',
    cannotWrite: 'Cannot send chat or moderate',
    cannotPrivate: 'Cannot read private monetary data',
    pipeline: 'Host-owned pipeline',
    pipelineCopy: 'The plugin only normalizes provider traffic. TikTools owns validation, feed, automation, points and analytics.',
    production: 'Production migration path',
    productionCopy: 'Production providers should move to authenticated IRC with chat:read or EventSub while keeping the same canonical event boundary.',
    stepOne: 'Keep this transport contract',
    stepTwo: 'Replace anonymous login with authenticated IRC or EventSub',
    stepThree: 'Let the host validate every canonical event',
    error: 'Connection error',
    actionFailed: 'The action failed.',
    statusFailed: 'Could not read the Twitch status.',
    phases: {
      stopped: 'Stopped',
      connecting: 'Connecting',
      connected: 'Connected',
      reconnecting: 'Reconnecting',
      failed: 'Failed',
    },
  },
  es: {
    eyebrow: 'Fuente Twitch en vivo',
    title: 'Twitch Live',
    lede: 'Lee el chat público de Twitch mediante una conexión IRC anónima y supervisada.',
    connection: 'Conexión',
    channel: 'Canal de Twitch',
    channelHint: 'Solo el nombre de login, sin # ni URL.',
    save: 'Guardar ajustes',
    saved: 'Canal guardado.',
    connect: 'Conectar',
    disconnect: 'Desconectar',
    connecting: 'Conectando…',
    invalid: 'Usa de 1 a 25 letras, números o guiones bajos.',
    worker: 'Proceso',
    attempts: 'Reintentos',
    retry: 'Próximo reintento',
    updated: 'Actualizado',
    never: 'Nunca',
    noChannel: 'Sin canal',
    running: 'Activo',
    stoppedWord: 'Detenido',
    yes: 'Sí',
    no: 'No',
    readonly: 'Acceso anónimo de solo lectura',
    readonlyCopy: 'Esta conexión de referencia no necesita token OAuth. El plugin puede recibir chat público, notificaciones de suscripción y Bits.',
    canRead: 'Chat público y Cheers',
    canSubs: 'Notificaciones de suscripción',
    cannotWrite: 'No puede enviar chat ni moderar',
    cannotPrivate: 'No lee datos monetarios privados',
    pipeline: 'Pipeline del host',
    pipelineCopy: 'El plugin solo normaliza el tráfico del proveedor. TikTools valida y controla feed, automatizaciones, puntos y analíticas.',
    production: 'Ruta de migración a producción',
    productionCopy: 'Los proveedores de producción deberían migrar a IRC autenticado con chat:read o EventSub manteniendo el mismo límite de eventos canónicos.',
    stepOne: 'Conservar este contrato de transporte',
    stepTwo: 'Sustituir el login anónimo por IRC autenticado o EventSub',
    stepThree: 'Permitir que el host valide cada evento canónico',
    error: 'Error de conexión',
    actionFailed: 'La acción falló.',
    statusFailed: 'No se pudo leer el estado de Twitch.',
    phases: {
      stopped: 'Detenido',
      connecting: 'Conectando',
      connected: 'Conectado',
      reconnecting: 'Reconectando',
      failed: 'Falló',
    },
  },
};

const t = computed(() => (locale.value.toLowerCase().startsWith('es') ? strings.es : strings.en));
const normalizedChannel = computed(() => channel.value.trim().toLowerCase());
const channelValid = computed(() => /^[a-z0-9_]{1,25}$/.test(normalizedChannel.value));
const activePhase = computed(() => status.value.phase || 'stopped');
const connectedLike = computed(() => ['connecting', 'connected', 'reconnecting'].includes(activePhase.value));
const phaseLabel = computed(() => {
  const labels = t.value.phases as Record<string, string>;
  return labels[activePhase.value] ?? activePhase.value;
});
const channelLabel = computed(() => status.value.channel || normalizedChannel.value || t.value.noChannel);
const heroChannelLabel = computed(() => (status.value.channel || normalizedChannel.value ? `#${channelLabel.value}` : channelLabel.value));
const retryLabel = computed(() => {
  const ms = status.value.retryAfterMs;
  if (!ms) return '—';
  return ms >= 1000 ? `${Math.ceil(ms / 1000)} s` : `${ms} ms`;
});
const updatedLabel = computed(() => {
  if (!status.value.updatedAt) return t.value.never;
  return new Date(status.value.updatedAt).toLocaleTimeString(locale.value);
});

function asRecord(value: unknown): UnknownRecord | null {
  return value && typeof value === 'object' && !Array.isArray(value) ? value as UnknownRecord : null;
}

function textOf(record: UnknownRecord, key: string): string | null {
  const value = record[key];
  return typeof value === 'string' && value.length > 0 ? value : null;
}

function numberOf(record: UnknownRecord, key: string): number | null {
  const value = record[key];
  return typeof value === 'number' && Number.isFinite(value) ? value : null;
}

function statusFrom(payload: unknown): TwitchStatus {
  const record = asRecord(payload) ?? {};
  const errorRecord = asRecord(record.error);
  return {
    phase: textOf(record, 'phase') ?? 'stopped',
    workerRunning: record.workerRunning === true,
    channel: textOf(record, 'channel'),
    message: textOf(record, 'message') ?? '',
    reconnectAttempt: numberOf(record, 'reconnectAttempt') ?? 0,
    retryAfterMs: numberOf(record, 'retryAfterMs'),
    updatedAt: numberOf(record, 'updatedAt'),
    errorCode: errorRecord ? textOf(errorRecord, 'code') : null,
    errorMessage: errorRecord ? textOf(errorRecord, 'message') : null,
  };
}

function outcomeResult(outcome: ActionOutcome): unknown {
  return Reflect.get(outcome, 'result');
}

function outcomeError(outcome: ActionOutcome): string | null {
  return outcome.error || (outcome.ok ? null : outcome.summary) || null;
}

async function refreshStatus(): Promise<void> {
  try {
    const outcome = await broker.executeAction('tiktools.twitch.status', {});
    if (!outcome.ok) {
      error.value = outcomeError(outcome) ?? t.value.statusFailed;
      return;
    }
    status.value = statusFrom(outcomeResult(outcome));
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : t.value.statusFailed;
  }
}

async function saveSettings(showNotice = true): Promise<boolean> {
  if (!channelValid.value) {
    error.value = t.value.invalid;
    return false;
  }
  saving.value = true;
  error.value = null;
  try {
    await broker.setSettings({ channel: normalizedChannel.value });
    if (showNotice) notice.value = t.value.saved;
    return true;
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : t.value.actionFailed;
    return false;
  } finally {
    saving.value = false;
  }
}

async function connect(): Promise<void> {
  if (!(await saveSettings(false))) return;
  busy.value = true;
  error.value = null;
  notice.value = null;
  try {
    const outcome = await broker.executeAction('tiktools.twitch.connect', { channel: normalizedChannel.value });
    if (!outcome.ok) error.value = outcomeError(outcome) ?? t.value.actionFailed;
    else notice.value = outcome.summary;
    await refreshStatus();
  } finally {
    busy.value = false;
  }
}

async function disconnect(): Promise<void> {
  busy.value = true;
  error.value = null;
  notice.value = null;
  try {
    const outcome = await broker.executeAction('tiktools.twitch.disconnect', {});
    if (!outcome.ok) error.value = outcomeError(outcome) ?? t.value.actionFailed;
    else notice.value = outcome.summary;
    await refreshStatus();
  } finally {
    busy.value = false;
  }
}

let timer = 0;
onMounted(async () => {
  broker.watchLocale((value) => {
    locale.value = value;
  });
  const settings = await broker.getSettings().catch(() => ({}));
  const saved = asRecord(settings)?.channel;
  if (typeof saved === 'string') channel.value = saved;
  await refreshStatus();
  timer = window.setInterval(() => {
    void refreshStatus();
  }, 2000);
});

onBeforeUnmount(() => {
  window.clearInterval(timer);
  broker.dispose();
});
</script>

<template>
  <main class="twitch-shell">
    <section class="hero">
      <div class="hero__copy">
        <p class="eyebrow">{{ t.eyebrow }}</p>
        <h1>{{ t.title }}</h1>
        <p>{{ t.lede }}</p>
      </div>
      <div
        class="hero-status"
        :data-phase="activePhase"
      >
        <span class="hero-status__pulse" />
        <div>
          <strong>{{ phaseLabel }}</strong>
          <span>{{ heroChannelLabel }}</span>
        </div>
      </div>
    </section>

    <p
      v-if="error"
      class="banner banner--error"
      role="alert"
    >
      {{ error }}
    </p>
    <p
      v-if="notice"
      class="banner banner--ok"
      role="status"
    >
      {{ notice }}
    </p>

    <div class="workspace">
      <div class="main-column">
      <section class="panel connection-panel">
        <header class="panel__header">
          <div>
            <p class="eyebrow">{{ t.connection }}</p>
            <h2>{{ channelLabel }}</h2>
          </div>
          <span
            class="state-pill"
            :data-phase="activePhase"
          >{{ phaseLabel }}</span>
        </header>

        <label
          class="field"
          for="twitch-channel"
        >
          <span>{{ t.channel }}</span>
          <div class="field__row">
            <input
              id="twitch-channel"
              v-model="channel"
              autocomplete="off"
              autocapitalize="none"
              spellcheck="false"
              maxlength="25"
              placeholder="shroud"
              :aria-invalid="channel.length > 0 && !channelValid"
              @keyup.enter="saveSettings()"
            >
            <button
              type="button"
              class="secondary"
              :disabled="saving || busy || !channelValid"
              @click="saveSettings()"
            >
              {{ t.save }}
            </button>
          </div>
          <small>{{ t.channelHint }}</small>
          <small
            v-if="channel.length > 0 && !channelValid"
            class="field-error"
          >{{ t.invalid }}</small>
        </label>

        <div class="connect-actions">
          <button
            type="button"
            class="primary"
            :disabled="busy || !channelValid || connectedLike"
            @click="connect"
          >
            {{ activePhase === 'connecting' ? t.connecting : t.connect }}
          </button>
          <button
            type="button"
            class="danger"
            :disabled="busy || activePhase === 'stopped'"
            @click="disconnect"
          >
            {{ t.disconnect }}
          </button>
        </div>

        <dl class="status-grid">
          <div>
            <dt>{{ t.worker }}</dt>
            <dd>{{ status.workerRunning ? t.running : t.stoppedWord }}</dd>
          </div>
          <div>
            <dt>{{ t.attempts }}</dt>
            <dd>{{ status.reconnectAttempt }}</dd>
          </div>
          <div>
            <dt>{{ t.retry }}</dt>
            <dd>{{ retryLabel }}</dd>
          </div>
          <div>
            <dt>{{ t.updated }}</dt>
            <dd>{{ updatedLabel }}</dd>
          </div>
        </dl>

        <div
          v-if="status.errorMessage"
          class="error-card"
        >
          <strong>{{ t.error }}</strong>
          <code v-if="status.errorCode">{{ status.errorCode }}</code>
          <p>{{ status.errorMessage }}</p>
        </div>
      </section>

      <section class="panel production-panel">
        <div>
          <p class="eyebrow">{{ t.production }}</p>
          <p class="panel-copy">{{ t.productionCopy }}</p>
        </div>
        <ol class="production-steps">
          <li>{{ t.stepOne }}</li>
          <li>{{ t.stepTwo }}</li>
          <li>{{ t.stepThree }}</li>
        </ol>
      </section>
      </div>

      <aside class="side-column">
        <section class="panel capability-panel">
          <p class="eyebrow">{{ t.readonly }}</p>
          <p class="panel-copy">{{ t.readonlyCopy }}</p>
          <ul class="capability-list">
            <li class="yes">{{ t.canRead }}</li>
            <li class="yes">{{ t.canSubs }}</li>
            <li>{{ t.cannotWrite }}</li>
            <li>{{ t.cannotPrivate }}</li>
          </ul>
        </section>

        <section class="panel pipeline-panel">
          <p class="eyebrow">{{ t.pipeline }}</p>
          <p class="panel-copy">{{ t.pipelineCopy }}</p>
          <div class="pipeline-flow">
            <span>Twitch IRC</span>
            <i />
            <span>Canonical events</span>
            <i />
            <span>TikTools host</span>
          </div>
        </section>
      </aside>
    </div>
  </main>
</template>
