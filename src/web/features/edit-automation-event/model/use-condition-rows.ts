import { computed, type Ref } from 'vue';
import type { ConditionMatchMode, EventFilter } from '../../../../automation/behavior/types.ts';
import {
  captureAlias,
  conditionFields,
  fieldKind,
  filterValues,
  isFilterMissing,
  isKnownField,
  needsValue,
  OPERATOR_CODE,
  operatorsForFilter,
} from '@/entities/automation/lib/conditions.ts';
import { useAutomationText } from '@/entities/automation/model/use-automation-text.ts';

/** Only one value per condition; `in` keeps its list because that is its meaning. */
export function toSimple(filter: EventFilter): EventFilter {
  const values = filterValues(filter);
  return {
    path: filter.path,
    operator: filter.operator,
    value: values[0] ?? '',
    ...(filter.operator === 'in' ? { values } : {}),
    ...(needsValue(filter.operator) ? { as: captureAlias(filter.as) } : {}),
  };
}

/**
 * What the conditions table shows for an event trigger: the fields the trigger offers, the flat condition
 * list (a legacy record with only `anyOf` reads as one OR list), a descriptor per row, and the
 * `{{ match.alias }}` token and label a condition exposes.
 */
export function useConditionRows(
  trigger: () => string,
  filters: Ref<EventFilter[]>,
  anyOf: Ref<EventFilter[][]>,
  matchMode: Ref<ConditionMatchMode>,
) {
  const { locale, operatorName } = useAutomationText();
  const fields = computed(() => conditionFields(trigger(), locale.value));

  /** A legacy record with only `anyOf` is shown as a flat OR list. */
  const conditions = computed(() =>
    matchMode.value === 'or' && filters.value.length === 0 && anyOf.value.length > 0
      ? anyOf.value.flat()
      : filters.value,
  );

  const rows = computed(() =>
    conditions.value.map((filter, index) => {
      const field = fields.value.find((entry) => entry.path === filter.path);
      const kind = fieldKind(trigger(), filter.path);
      const options = field?.options ?? [];
      return {
        index,
        filter,
        field,
        kind,
        options,
        known: isKnownField(trigger(), filter.path),
        operators: operatorsForFilter(trigger(), filter.path).map((operator) => ({
          value: operator,
          label: `${operatorName(operator)}  ${OPERATOR_CODE[operator]}`,
        })),
        missing: isFilterMissing(filter, options),
      };
    }),
  );

  /** The token that inserts this condition's captured value into an action. */
  function captureToken(index: number): string {
    const alias = captureAlias(conditions.value[index]?.as) ?? String(index);
    return `{{ match.${alias} }}`;
  }

  function conditionLabel(index: number): string {
    const filter = conditions.value[index];
    if (filter === undefined) return '';
    return `${index + 1}. ${filter.path} ${OPERATOR_CODE[filter.operator]} ${filterValues(filter).join(', ')}`;
  }

  return { fields, conditions, rows, captureToken, conditionLabel };
}
