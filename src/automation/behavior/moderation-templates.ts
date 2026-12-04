import {
  registerConditionTemplates,
  type ConditionTemplate,
} from './condition-templates.ts';

/**
 * Moderation condition templates for chat: three strictness levels over the
 * neural moderation evidence (`intel.providers.moderation`), not repetition
 * heuristics — the d1-omni decision middleware already reads the message
 * semantically, so gating on its severity verdict is what moderation means.
 *
 * Higher level means stricter: fewer messages pass the filter and reach the
 * action. These presets matter when the global decision suppression is
 * lenient or disabled and single events need their own gate.
 */
export function moderationConditionTemplates(): ConditionTemplate[] {
  const confidenceParam = (fallback: string): NonNullable<ConditionTemplate['params']> => [
    {
      key: 'confidence',
      label: { default: 'Confidence threshold', i18key: 'automations.moderation.threshold' },
      hint: { default: 'Verdicts at or above this confidence pass.', i18key: 'automations.moderation.thresholdHint' },
      kind: 'number',
      default: fallback,
      min: 0,
      max: 1,
      step: 0.05,
    },
  ];
  const severityPath = 'event.intel.providers.moderation.comment.moderation.severity';
  const confidencePath = 'event.intel.providers.moderation.comment.moderation.confidence';
  return [
    {
      id: 'moderation-low',
      title: { default: 'Moderation: Low', i18key: 'automations.moderation.low' },
      description: { default: 'Lenient: everything passes except high-severity verdicts.', i18key: 'automations.moderation.lowDesc' },
      triggers: ['tiktok.chat'],
      rows: [{ path: severityPath, operator: 'neq', value: 'high' }],
    },
    {
      id: 'moderation-medium',
      title: { default: 'Moderation: Medium', i18key: 'automations.moderation.medium' },
      description: { default: 'Balanced: only clean verdicts pass.', i18key: 'automations.moderation.mediumDesc' },
      triggers: ['tiktok.chat'],
      rows: [{ path: severityPath, operator: 'eq', value: 'low' }],
    },
    {
      id: 'moderation-high',
      title: { default: 'Moderation: High', i18key: 'automations.moderation.high' },
      description: { default: 'Strict: only clean verdicts with a confident classifier pass.', i18key: 'automations.moderation.highDesc' },
      triggers: ['tiktok.chat'],
      params: confidenceParam('0.7'),
      rows: [
        { path: severityPath, operator: 'eq', value: 'low' },
        { path: confidencePath, operator: 'gte', value: { param: 'confidence' } },
      ],
    },
  ];
}

/** Registers the moderation templates. Idempotent: re-registering replaces by id. */
export function registerModerationTemplates(): void {
  registerConditionTemplates(moderationConditionTemplates());
}
