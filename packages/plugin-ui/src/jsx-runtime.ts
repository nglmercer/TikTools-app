/** Vue JSX runtime for install-time-lowered plugin components. */
import { Fragment, h } from 'vue';
import type { Component } from 'vue';

export { Fragment };

export function jsx(
  type: string | Component,
  props: Record<string, unknown>,
  key?: unknown,
) {
  const children: unknown = props.children;
  delete props.children;
  if (key !== undefined) {
    props.key = key;
  }
  return Reflect.apply(h, null, [type, props, children]);
}

export function jsxs(
  type: string | Component,
  props: Record<string, unknown>,
  key?: unknown,
) {
  return jsx(type, props, key);
}

export function jsxDEV(
  type: string | Component,
  props: Record<string, unknown>,
  key?: unknown,
) {
  return jsx(type, props, key);
}
