<script setup lang="ts">
import { computed, ref, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import type { JsonObject } from '../../../../automation/types.ts';
import type { PluginUiNode } from '../../../../plugin-ui/index.ts';
import { toSettingValues } from '../../../../shared/settings-values.ts';
import { fieldOptionsFor } from '@/entities/plugin/lib/plugin-options.ts';
import { readBinding, runAction, writeBinding, type BindingValue } from '@/entities/plugin/lib/plugin-ui-runtime.ts';
import type { PluginUiContext } from '@/entities/plugin/model/plugin-ui-context.ts';
import type { PluginActionOutcome } from '@/entities/plugin/model/plugins-state.ts';
import PluginConnectionEditor from '@/features/configure-plugin-connection/ui/PluginConnectionEditor.vue';
import PluginActionStatus from './PluginActionStatus.vue';
import { PLUGIN_NODE_CLASSES } from './plugin-node-classes.ts';
import { localizedText } from '@/shared/i18n/i18n.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseGroupBox from '@/shared/ui/group-box/BaseGroupBox.vue';
import BaseSchemaForm from '@/shared/ui/schema-form/BaseSchemaForm.vue';
import { withSchemaDefaults } from '@/shared/ui/schema-form/lib/schema-fields.ts';
import BaseSlider from '@/shared/ui/slider/BaseSlider.vue';

defineOptions({ name: 'PluginUiNode' });

const props = defineProps<{
  node: PluginUiNode;
  context: PluginUiContext;
  nodeKey: string;
}>();

const { t } = useI18n();
const id = useId();

type ActionFeedback = { busy: boolean; outcome?: PluginActionOutcome };
const actionFeedback = ref<Record<string, ActionFeedback>>({});

const title = computed(() => {
  const node = props.node;
  return node.title ? localizedText(node.title) : node.label ? localizedText(node.label) : '';
});
const custom = computed(() => props.context.customNodes[(props.node as { type: string }).type]);
const label = computed(() => (props.node.label ? localizedText(props.node.label) : ''));
const children = computed(() => (props.node.type === 'stack' || props.node.type === 'card' ? props.node.children : []));
type ChildEntry = { node: PluginUiNode; index: number };
type ChildItem = { key: string; buttons: boolean; node: ChildEntry; entries: ChildEntry[] };
const childItems = computed<ChildItem[]>(() => {
  const items: ChildItem[] = [];
  let index = 0;
  while (index < children.value.length) {
    const child = children.value[index];
    if (!child) break;
    if (child.type !== 'button') {
      items.push({ key: `node-${index}`, buttons: false, node: { node: child, index }, entries: [{ node: child, index }] });
      index += 1;
      continue;
    }
    const first = { node: child, index };
    const entries: ChildEntry[] = [first];
    const start = index;
    index += 1;
    while (index < children.value.length) {
      const button = children.value[index];
      if (!button || button.type !== 'button') break;
      entries.push({ node: button, index });
      index += 1;
    }
    items.push({ key: `buttons-${start}-${index}`, buttons: true, node: first, entries });
  }
  return items;
});

function pluginNodeKey(value: unknown): string | undefined {
  if (value === null || typeof value !== 'object' || !('key' in value)) return undefined;
  const key = Reflect.get(value, 'key');
  return typeof key === 'string' && key !== '' ? key : undefined;
}

const bound = computed<BindingValue | undefined>(() => ('bind' in props.node ? readBinding(props.context, props.node.bind) : undefined));

const formSchema = computed(() => (props.node.type === 'form' ? (props.node.schema ?? props.context.settings.state?.schema) : undefined));
const formHints = computed(() => (props.node.type === 'form' ? (props.node.uiHints ?? props.context.settings.state?.uiHints) : undefined));
const formValues = computed<JsonObject>({
  get: () =>
    withSchemaDefaults(props.context.formDrafts.get(props.nodeKey) ?? props.context.settings.state?.values ?? {}, formSchema.value),
  set: (next) => props.context.formDrafts.set(props.nodeKey, next),
});
const fieldOptions = computed(() => fieldOptionsFor(formHints.value, props.context.options.values));

const selectOptions = computed(() => {
  const node = props.node;
  if (node.type !== 'select') return [];
  const fromSource = node.optionsFrom ? (props.context.options.values[node.optionsFrom] ?? []) : [];
  if (fromSource.length) return fromSource.map((option) => ({ value: option.value, label: option.label }));
  return (node.options ?? []).map((option) => ({ value: option.value, label: localizedText(option.label) }));
});
const listOptions = computed(() => (props.node.type === 'list' ? (props.context.options.values[props.node.optionsFrom] ?? []) : []));
const listError = computed(() => (props.node.type === 'list' ? props.context.options.errors[props.node.optionsFrom] : undefined));
const rangeValue = computed(() => {
  if (props.node.type !== 'range') return 0;
  return typeof bound.value === 'number' ? bound.value : (props.node.min ?? 0);
});

function write(value: BindingValue | undefined): void {
  if (value !== undefined && 'bind' in props.node) writeBinding(props.context, props.node.bind, value);
}

function saveForm(): void {
  const values = props.context.formDrafts.get(props.nodeKey) ?? props.context.settings.state?.values;
  if (values) props.context.settings.save(toSettingValues(values));
}

function actionKey(node: PluginUiNode): string {
  if (node.type !== 'button') return '';
  return node.action.type === 'plugin-action' ? node.action.actionType : node.action.type;
}

function feedbackFor(node: PluginUiNode): ActionFeedback | undefined {
  return actionFeedback.value[actionKey(node)];
}

function isActionDisabled(node: PluginUiNode): boolean {
  if (node.type !== 'button') return false;
  if (feedbackFor(node)?.busy) return true;
  if (!node.disabledWhen) return false;
  const value = readBinding(props.context, node.disabledWhen.bind);
  return typeof value === 'string' && node.disabledWhen.values.includes(value);
}

async function pressNode(node: PluginUiNode): Promise<void> {
  if (node.type !== 'button') return;
  const key = actionKey(node);
  if (actionFeedback.value[key]?.busy) return;
  actionFeedback.value = { ...actionFeedback.value, [key]: { busy: true } };
  try {
    const outcome = await runAction(props.context, node.action);
    actionFeedback.value = { ...actionFeedback.value, [key]: { busy: false, outcome: outcome ?? undefined } };
  } catch {
    actionFeedback.value = { ...actionFeedback.value, [key]: { busy: false } };
  }
}

function press(): void {
  void pressNode(props.node);
}

function feedbackText(node: PluginUiNode): string {
  const feedback = feedbackFor(node);
  if (!feedback) return '';
  if (feedback.busy) return t('plugins.page.working');
  return feedback.outcome?.error ?? feedback.outcome?.summary ?? '';
}

function statusToneClass(tone: string | undefined): string {
  if (tone === 'ok') return PLUGIN_NODE_CLASSES.statusOk;
  if (tone === 'error') return PLUGIN_NODE_CLASSES.statusError;
  return '';
}

function actionLabel(node: PluginUiNode): string {
  if (node.type !== 'button') return '';
  return node.title ? localizedText(node.title) : node.label ? localizedText(node.label) : '';
}
</script>

<template>
  <div
    v-if="node.type === 'stack'"
    class="ui-plugin-node-stack"
    :data-plugin-node="node.key"
  >
    <template
      v-for="item in childItems"
      :key="item.key"
    >
      <div
        v-if="item.buttons"
        class="ui-plugin-node-actions"
      >
        <template
          v-for="entry in item.entries"
          :key="entry.index"
        >
          <BaseButton
            size="sm"
            :variant="entry.node.type === 'button' ? (entry.node.variant ?? 'default') : 'default'"
            :disabled="isActionDisabled(entry.node)"
            :data-plugin-node="entry.node.key"
            @click="pressNode(entry.node)"
          >
            {{ actionLabel(entry.node) }}
          </BaseButton>
          <span
            v-if="feedbackText(entry.node)"
            class="ui-plugin-node-action-feedback"
            :class="{ 'ui-plugin-node-action-feedback-error': feedbackFor(entry.node)?.outcome?.ok === false }"
            role="status"
          >{{ feedbackText(entry.node) }}</span>
        </template>
      </div>
      <PluginUiNode
        v-else
        :node="item.node.node"
        :context="context"
        :node-key="`${nodeKey}/${item.node.index}`"
      />
    </template>
  </div>
  <BaseGroupBox
    v-else-if="node.type === 'card'"
    :title="title"
    :data-plugin-node="node.key"
  >
    <!-- A card is a titled stack: draw its children through the stack branch instead of repeating it. -->
    <PluginUiNode
      :node="{ type: 'stack', children: node.children }"
      :context="context"
      :node-key="`${nodeKey}/body`"
    />
  </BaseGroupBox>
  <section
    v-else-if="node.type === 'text'"
    :class="PLUGIN_NODE_CLASSES.text"
    :data-plugin-node="node.key"
  >
    <h3
      v-if="title"
      class="ui-plugin-node-heading"
    >
      {{ title }}
    </h3>
    <p :class="PLUGIN_NODE_CLASSES.copy">{{ localizedText(node.text) }}</p>
  </section>
  <p
    v-else-if="node.type === 'status'"
    :class="[PLUGIN_NODE_CLASSES.status, statusToneClass(node.tone)]"
    role="status"
    :data-plugin-node="node.key"
  >
    {{ localizedText(node.text) }}
  </p>
  <hr
    v-else-if="node.type === 'separator'"
    class="ui-plugin-node-separator"
    :data-plugin-node="node.key"
  >
  <section
    v-else-if="node.type === 'form'"
    class="ui-plugin-node-form"
    :data-plugin-node="node.key"
  >
    <h3
      v-if="title"
      class="ui-plugin-node-heading"
    >
      {{ title }}
    </h3>
    <template v-if="formSchema">
      <BaseSchemaForm
        v-model="formValues"
        :schema="formSchema"
        :ui-hints="formHints"
        :field-options="fieldOptions"
        :open-media-picker="context.media.pick"
      />
      <div class="ui-plugin-node-actions">
        <BaseButton
          variant="primary"
          size="sm"
          :disabled="!context.settings.state"
          @click="saveForm"
        >
          {{ t('plugins.page.save') }}
        </BaseButton>
      </div>
    </template>
  </section>
  <PluginConnectionEditor
    v-else-if="node.type === 'connection'"
    :plugin-id="context.pluginId"
    :plugin-name="context.pluginName"
    :settings="context.settings.state"
    :connection="context.connection.state"
    :action-options="context.options.values"
    :open-media-picker="context.media.pick"
    :supports-token-import="context.provisioning.supportsImport"
    :supports-token-discovery="context.provisioning.supportsDiscovery"
    :supports-provisioning="context.provisioning.supported"
    :provision-state="context.provisioning.state"
    @load-settings="context.settings.get()"
    @load-options="context.options.get($event)"
    @save="(_id, values) => context.settings.save(values)"
    @test="context.connection.test()"
    @import-token="(_id, options) => context.provisioning.importToken(options)"
    :data-plugin-node="node.key"
    @provision="(_id, username, password) => context.provisioning.provision(username, password)"
  />
  <PluginActionStatus
    v-else-if="node.type === 'action-status'"
    :node="node"
    :context="context"
    :data-plugin-node="node.key"
  />
  <section
    v-else-if="node.type === 'list'"
    class="ui-plugin-node-list"
    :data-plugin-node="node.key"
  >
    <h3
      v-if="title"
      class="ui-plugin-node-heading"
    >
      {{ title }}
    </h3>
    <p
      v-if="listError"
      :class="[PLUGIN_NODE_CLASSES.status, PLUGIN_NODE_CLASSES.statusError]"
      role="status"
    >
      {{ listError }}
    </p>
    <ul
      v-if="listOptions.length"
      class="ui-plugin-node-options"
    >
      <li
        v-for="option in listOptions"
        class="ui-plugin-node-option"
        :key="option.value"
      >
        <span>{{ option.label }}</span>
        <code class="ui-plugin-node-option-value">{{ option.value }}</code>
      </li>
    </ul>
    <p
      v-else-if="!listError"
      class="ui-plugin-node-muted"
    >
      {{ t('plugins.page.listEmpty') }}
    </p>
    <div class="ui-plugin-node-actions">
      <BaseButton
        size="sm"
        @click="context.options.get(node.optionsFrom, true)"
      >
        {{ t('plugins.page.refresh') }}
      </BaseButton>
    </div>
  </section>
  <div
    v-else-if="node.type === 'select'"
    class="ui-plugin-node-control"
    :data-plugin-node="node.key"
  >
    <label
      v-if="label"
      class="ui-plugin-node-control-label"
      :for="id"
    >{{ label }}</label>
    <BaseComboBox
      :id="id"
      :model-value="typeof bound === 'string' ? bound : undefined"
      :options="selectOptions"
      @update:model-value="write($event)"
    />
  </div>
  <div
    v-else-if="node.type === 'range'"
    class="ui-plugin-node-control"
    :data-plugin-node="node.key"
  >
    <label
      v-if="label"
      class="ui-plugin-node-control-label"
      :for="id"
    >{{ label }} <output>{{ rangeValue }}</output></label>
    <BaseSlider
      :id="id"
      :model-value="rangeValue"
      :min="node.min ?? 0"
      :max="node.max ?? 1"
      :step="node.step ?? 0.01"
      @update:model-value="write($event)"
    />
  </div>
  <BaseCheckbox
    v-else-if="node.type === 'checkbox'"
    :model-value="bound === true"
    :data-plugin-node="node.key"
    @update:model-value="write($event)"
  >
    {{ label }}
  </BaseCheckbox>
  <div
    v-else-if="node.type === 'button'"
    class="ui-plugin-node-actions"
    :data-plugin-node="node.key"
  >
    <BaseButton
      size="sm"
      :variant="node.variant ?? 'default'"
      :disabled="isActionDisabled(node)"
      @click="press"
    >
      {{ title }}
    </BaseButton>
    <span
      v-if="feedbackText(node)"
      class="ui-plugin-node-action-feedback"
      :class="{ 'ui-plugin-node-action-feedback-error': feedbackFor(node)?.outcome?.ok === false }"
      role="status"
    >{{ feedbackText(node) }}</span>
  </div>
  <component
    :is="custom"
    v-else-if="custom"
    :node="node"
    :context="context"
    :node-key="nodeKey"
    :data-plugin-node="pluginNodeKey(node)"
  />
  <p
    v-else
    class="ui-plugin-node-muted"
    :data-plugin-node="pluginNodeKey(node)"
  >
    {{ t('plugins.page.unsupported') }}
  </p>
</template>
