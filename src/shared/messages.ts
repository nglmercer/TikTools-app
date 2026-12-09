import type {
  BehaviorRun,
  BehaviorSnapshot,
  LiveAction,
  LiveEvent,
} from '../automation/behavior/types.ts';
import type {
  AutomationEvent,
  AutomationScriptAnalysis,
  JsonObject,
  NodeDefinition,
  WorkflowGraph,
} from '../automation/types.ts';
import type { LiveEmote } from './emotes/types.ts';
import type { JsonValue } from './json.ts';

/** Full-JSON settings values: nested objects and arrays round-trip untouched. */
export type PluginSettingValues = Record<string, JsonValue>;

export type MediaKind = 'audio' | 'video' | 'image' | 'other';
export type MediaPickerMode = 'file' | 'directory';

export type MediaPickerOptions = {
  mode?: MediaPickerMode;
  kind?: MediaKind;
  title?: string;
  initialDirectory?: string;
  extensions?: string[];
};

export type MediaFileRef = {
  referenceVersion: number;
  path: string;
  directory: string;
  name: string;
  extension: string;
  kind?: MediaKind;
  sizeBytes: number;
  modifiedAt?: number;
  mimeType?: string;
};

export type MediaDirectoryRef = {
  referenceVersion: number;
  path: string;
  name: string;
};

export type MediaSelection =
  | { type: 'file'; file: MediaFileRef }
  | { type: 'directory'; directory: MediaDirectoryRef };

export type MediaSelectionHandler = (selection: MediaSelection | null, error?: string) => void;
export type OpenMediaPicker = (options: MediaPickerOptions, onSelected: MediaSelectionHandler) => void;

/** Display metadata carried by host-owned option sources (`host.gifts`). */
export type ActionOptionMeta = {
  giftId?: string;
  diamondCount?: number;
  iconUrl?: string;
};

export type ActionOptionItem = { value: string; label: string; disabled?: boolean; meta?: ActionOptionMeta };

export type UiEvent = {
  kind:
    | 'chat' | 'gift' | 'like' | 'member' | 'social'
    | 'subscribe' | 'envelope' | 'control' | 'question' | 'room_pin' | 'room_notice' | 'banner' | 'goal_update' | 'link_mic';
  author: string;
  nickname?: string;
  text: string;
  avatarUrl?: string;
  points?: number;
  level?: number;
  pointsDelta?: number;
  isSubscriber?: boolean;
  isModerator?: boolean;
  /** Room and canonical type survive reconnects and distinguish emote-only chat. */
  roomId?: string;
  creatorId?: string;
  sourceType?: string;
  /** Host-stamped provider plugin ID for plugin-owned live platforms. */
  platform?: string;
  /** Host correlation ID, also the original automation event ID when mapped. */
  correlationId?: string;
  /** Authoritative journal delivery cursor, preserved through browser/CLI IPC. */
  feedCursor?: number;
  giftDetails?: {
    giftId?: string;
    name: string;
    count: number;
    diamonds: number;
    imageUrl?: string;
    /**
     * Streak grouping for combo gifts (TikTok `group_id`). When present and
     * non-zero, successive packets with the same sender + gift + group belong
     * to one combo: intermediates carry `repeatEnd: false`, the final packet
     * carries `repeatEnd: true`. Each packet is displayed as its own live row.
     */
    groupId?: string;
    /** True on the final packet of a streakable combo. */
    repeatEnd?: boolean;
    /** True when the catalog marks this gift as streakable/comboable. */
    streakable?: boolean;
  };
  /** Original likes in this TikTok packet; unchanged for integrations. */
  likeCount?: number;
  /** Observed likes sent by this viewer in the current room session. */
  likeUserTotal?: number;
  /** Stable viewer identity used only to coalesce visual feed rows. */
  likeViewerKey?: string;
  /**
   * Emote metadata for a chat comment or emote-only message, when the signer
   * supplies it. Renderers fall back to the raw `text` when it is missing.
   */
  emotes?: LiveEmote[];
  /** Stable TikTok message identity (string: snowflake ids exceed JS safe ints). */
  msgId?: string;
  /** True when TikTok replays the message as room history (reconnect replay). */
  isHistory?: boolean;
  // raw i18n keys + params for the renderer to localize
  i18nKey?: string;
  i18nParams?: Record<string, string | number>;
};

export type PointsConfig = {
  currencyName: string;
  pointsPerCoin: number;
  pointsPerCoinEnabled: boolean;
  pointsPerShare: number;
  pointsPerShareEnabled: boolean;
  pointsPerChat: number;
  pointsPerChatEnabled: boolean;
  pointsPerLike: number;
  pointsPerLikeEnabled: boolean;
  pointsPerFollow: number;
  pointsPerFollowEnabled: boolean;
  pointsPerJoin: number;
  pointsPerJoinEnabled: boolean;
  subBonusMultiplier: number;
  pointsPerLevel: number;
};

export type ViewerRecord = {
  uniqueId: string;
  userId?: string;
  nickname?: string;
  avatarUrl?: string;
  points: number;
  level: number;
  isSubscriber: boolean;
  totalChats: number;
  totalCoins: number;
  totalLikes: number;
  totalShares: number;
  firstSeen: number;
  lastSeen: number;
};

export type CreatorRecord = {
  uniqueId: string;
  roomId: string | null;
  nickname: string | null;
  avatarUrl: string | null;
  title: string | null;
  lastConnected: number;
  connectCount: number;
  displayId?: string;
};

export type AutomationWorkflowRecord = {
  id: string;
  name: string;
  enabled: boolean;
  graph: WorkflowGraph;
  createdAt: number;
  updatedAt: number;
};

export type PageMessage =
  | { type: 'connect'; uniqueId: string; sessionCookie: string; roomId?: string }
  | { type: 'pick-live'; sessionCookie: string }
  | ({ type: 'open-media-picker'; requestId: string } & Required<Pick<MediaPickerOptions, 'mode' | 'kind'>> & Omit<MediaPickerOptions, 'mode' | 'kind'>)
  | { type: 'disconnect' }
  | { type: 'get-points-config' }
  | { type: 'update-points-config'; config: Partial<PointsConfig> }
  | { type: 'get-leaderboard'; limit?: number }
  | { type: 'reset-points'; uniqueId?: string }
  | { type: 'adjust-points'; uniqueId: string; delta: number }
  | { type: 'get-creator'; uniqueId?: string }
  | { type: 'get-recent-creators'; limit?: number }
  | { type: 'get-app-state'; keys?: string[] }
  | { type: 'set-app-state'; key: string; value: string }
  | { type: 'clear-creator-history' }
  | { type: 'debug-gift'; giftId?: string }
  | { type: 'get-automation-workflows' }
  | { type: 'get-automation-nodes' }
  | { type: 'get-automation-context' }
  | { type: 'save-automation-workflow'; graph: WorkflowGraph }
  | { type: 'delete-automation-workflow'; id: string }
  | { type: 'set-automation-workflow-enabled'; id: string; enabled: boolean }
  | {
      type: 'analyze-automation-script';
      nodeId: string;
      source: string;
      offset: number;
      eventType?: string;
    }
  | { type: 'get-gift-catalog' }
  | { type: 'get-behavior' }
  | { type: 'save-action'; action: LiveAction }
  | { type: 'delete-action'; id: string }
  | { type: 'set-action-enabled'; id: string; enabled: boolean }
  | { type: 'test-action'; action: LiveAction; trigger?: string }
  | { type: 'save-event'; event: LiveEvent }
  | { type: 'delete-event'; id: string }
  | { type: 'set-event-enabled'; id: string; enabled: boolean }
  | { type: 'test-event'; event: LiveEvent }
  | { type: 'set-plugin-install'; id: string; installed: boolean }
  | { type: 'install-plugin-package'; path: string; replaceExisting?: boolean }
  | { type: 'uninstall-plugin-package'; id: string }
  | { type: 'set-plugin-enabled'; id: string; enabled: boolean }
  | { type: 'get-plugin-settings'; id: string }
  | { type: 'save-plugin-settings'; id: string; values: PluginSettingValues }
  | { type: 'get-action-options'; source: string; refresh?: boolean; context?: JsonObject }
  | { type: 'execute-plugin-action'; actionType: string; config: PluginSettingValues }
  | { type: 'test-plugin-connection'; id: string }
  | { type: 'provision-plugin-token'; id: string; username: string; password: string }
  | { type: 'test-processor'; pluginId: string; processorId: string; event: AutomationEvent }
  | { type: 'get-processor-status' }
  | {
      type: 'get-analytics-summary';
      creatorUniqueId?: string;
      startDay?: number;
      endDay?: number;
      limit?: number;
    };

export type GiftCatalogEntry = {
  id: string;
  name: string;
  diamondCount: number;
  iconUrl?: string;
};

/** Core-owned ranking of observed likes in one live room (not points). */
export type LikeLeaderPayload = {
  rank: number;
  score: number;
  uniqueId: string;
  nickname: string;
  avatarUrl?: string;
  userId: string;
};

export type TopViewerPayload = {
  rank: number;
  score: number;
  delta: number;
  uniqueId: string;
  nickname: string;
  avatarUrl?: string;
  userId: string;
};

export type HotkeyBackendCapabilities = {
  globalChords: boolean;
  arbitraryKeys: boolean;
  sequences: boolean;
  keyRelease: boolean;
};

export type HotkeyBackendStatus = {
  backend: string;
  state: string;
  detail: string;
  summary: string;
  capabilities?: Partial<HotkeyBackendCapabilities>;
};

export type HotkeyStatusData = {
  platform: string;
  session: string;
  backends: HotkeyBackendStatus[];
};

export type HostMessage =
  | {
      type: 'connection';
      status: 'connecting' | 'connected' | 'disconnected';
      uniqueId?: string;
      title?: string;
      roomId?: string;
      avatarUrl?: string;
    }
  | { type: 'live-event'; event: UiEvent }
  | { type: 'shell-menu-action'; id: string }
  | { type: 'room-stats'; viewers: number; totalUsers: number; topViewers: TopViewerPayload[] }
  | { type: 'reconnecting'; attempt: number; delayMs: number }
  | { type: 'error'; phase: 'connect' | 'live'; message: string }
  | { type: 'media-selected'; requestId: string; selection?: MediaSelection; error?: string }
  | { type: 'points-config'; config: PointsConfig }
  | { type: 'leaderboard'; viewers: ViewerRecord[] }
  | {
      type: 'points-awarded';
      uniqueId: string;
      delta: number;
      totalPoints: number;
      level: number;
    }
  | { type: 'creator-state'; creator: CreatorRecord | null }
  | { type: 'recent-creators'; creators: CreatorRecord[] }
  | { type: 'app-state'; state: Record<string, string> }
  | { type: 'gift-catalog'; gifts: GiftCatalogEntry[] }
  | { type: 'gift-debug'; giftId?: string; iconUrl?: string; hasIcon: boolean; totalGifts: number }
  | { type: 'automation-workflows'; workflows: AutomationWorkflowRecord[] }
  | { type: 'automation-node-catalog'; nodes: NodeDefinition[] }
  | { type: 'automation-context'; event: AutomationEvent | null; capturedAt?: number }
  | { type: 'automation-script-analysis'; analysis: AutomationScriptAnalysis }
  | { type: 'automation-error'; message: string }
  | { type: 'hotkey-status'; status: HotkeyStatusData }
  | { type: 'behavior'; snapshot: BehaviorSnapshot }
  | { type: 'behavior-runs'; runs: BehaviorRun[] }
  | { type: 'behavior-test-result'; runs: BehaviorRun[] }
  | { type: 'behavior-error'; message: string }
  | { type: 'plugin-settings'; id: string; schema: JsonObject; uiHints?: JsonObject; values: JsonObject }
  | {
      type: 'plugin-progress';
      pluginId: string;
      state: 'downloading' | 'loading' | 'ready' | 'failed';
      progress?: number;
      message: string;
    }
  | { type: 'action-options'; source: string; options: ActionOptionItem[]; selected?: string; error?: string }
  | {
      type: 'plugin-action-result';
      actionType: string;
      ok: boolean;
      summary: string;
      logs: string[];
      durationMs: number;
      error?: string;
    }
  | { type: 'plugin-connection-result'; id: string; ok: boolean; latencyMs: number; error?: string }
  | { type: 'plugin-provision-result'; id: string; ok: boolean; error?: string }
  | { type: 'plugin-install-result'; success: true; id: string; version: string; replaced: boolean }
  | {
      type: 'plugin-install-result';
      success: false;
      code: 'already-installed' | 'invalid-package' | 'incompatible' | 'io-error' | 'unknown';
      error: string;
    }
  | { type: 'plugin-uninstall-result'; success: true; id: string }
  | { type: 'plugin-uninstall-result'; success: false; id: string; error: string }
  | {
      type: 'processor-test-result';
      pluginId: string;
      processorId: string;
      ok: boolean;
      durationMs: number;
      result: JsonObject;
      error?: string;
    }
  | { type: 'processor-status'; processors: ProcessorStatusEntry[] }
  | { type: 'analytics-summary'; summary: AnalyticsSummaryData };

export type ProcessorStatusMetrics = {
  calls: number;
  successes: number;
  failures: number;
  timeouts: number;
  queueTimeouts: number;
  skippedCircuitOpen: number;
  skippedOverloaded: number;
  averageLatencyMs: number;
  maxLatencyMs: number;
  lastError?: string;
  lastSuccessAt?: number;
};

export type ProcessorStatusEntry = {
  pluginId: string;
  processorId: string;
  eventTypes: string[];
  timeoutMs: number;
  priority: number;
  status: 'ready' | 'disabled' | 'unavailable' | 'degraded' | 'circuit-open';
  metrics: ProcessorStatusMetrics;
};

export type AnalyticsTotals = {
  chats: number;
  giftEvents: number;
  gifts: number;
  diamonds: number;
  likeEvents: number;
  likes: number;
  joins: number;
  follows: number;
  shares: number;
  peakViewers: number;
};

export type AnalyticsDayRow = {
  day: number;
} & AnalyticsTotals;

export type AnalyticsTopViewer = {
  uniqueId: string;
  chats: number;
  gifts: number;
  diamonds: number;
  likes: number;
  shares: number;
  interactions: number;
  lastSeen: number;
  avatarUrl?: string;
};

export type AnalyticsHourRow = {
  hour: number;
} & AnalyticsTotals;

/** One broadcast inside the requested span. Counter totals aggregate the
 * hourly rows overlapping the session window — exact when the creator is
 * offline outside sessions, approximate at the edges otherwise.
 * `endedAt` is null while the session is still live. */
export type AnalyticsSessionRow = {
  startedAt: number;
  endedAt: number | null;
  peakViewers: number;
} & AnalyticsTotals;

/** Unique-viewer retention split for the span: `activeViewers` counts
 * distinct viewers with any activity in range, `newViewers` those whose
 * first-ever interaction happened inside it. The difference is returning. */
export type AnalyticsAudience = {
  activeViewers: number;
  newViewers: number;
};

export type AnalyticsSummaryData = {
  creatorUniqueId: string;
  startDay: number;
  endDay: number;
  totals: AnalyticsTotals;
  days: AnalyticsDayRow[];
  topViewers: AnalyticsTopViewer[];
  sessions: number;
  /** True per-hour counters. Single-day spans carry that day's hours;
   * multi-day spans carry the hour-of-day pattern summed across the range
   * (peak viewers stay a max, not a sum). Empty for hosts predating the
   * hourly table. */
  hours: AnalyticsHourRow[];
  /** Broadcasts overlapping the span, newest first, capped at 200. */
  sessionList: AnalyticsSessionRow[];
  audience: AnalyticsAudience;
};
