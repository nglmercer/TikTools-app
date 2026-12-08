<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseDialog from '@/shared/ui/dialog/BaseDialog.vue';
import BasePasswordField from '@/shared/ui/text-field/BasePasswordField.vue';
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconLink from '@/shared/ui/icon/icons/IconLink.vue';

const props = withDefaults(defineProps<{
  /** Redacted display URL; the full URL only leaves via the copy action. */
  url: string;
  copied?: boolean;
  disabled?: boolean;
}>(), { copied: false, disabled: false });

const emit = defineEmits<{ copy: [] }>();
const { t } = useI18n();
const open = ref(false);
</script>

<template>
  <BaseIconButton
    data-guide="overlay-url"
    :label="t('overlays.source.title')"
    :hint="t('overlays.source.note')"
    size="sm"
    @click="open = true"
  >
    <IconLink />
  </BaseIconButton>
  <BaseDialog
    v-model:open="open"
    class="source-url-dialog"
    :title="t('overlays.source.title')"
    :width="520"
  >
    <BasePasswordField
      id="overlay-source-url"
      class="source-url-dialog__field"
      :model-value="props.url"
      readonly
      spellcheck="false"
      :aria-label="t('overlays.source.title')"
    />
    <p class="source-url-dialog__note">
      {{ t('overlays.source.note') }}
    </p>
    <template #footer>
      <BaseButton
        variant="primary"
        :disabled="props.disabled"
        @click="emit('copy')"
      >
        <template #icon>
          <IconCheck v-if="props.copied" />
          <IconCopy v-else />
        </template>{{ props.copied ? t('overlays.source.copied') : t('overlays.source.copy') }}
      </BaseButton>
    </template>
  </BaseDialog>
</template>
