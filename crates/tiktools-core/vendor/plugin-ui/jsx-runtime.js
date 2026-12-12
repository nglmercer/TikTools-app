/** Vue JSX runtime for install-time-lowered plugin components. */
import { Fragment, h } from '../vue.js';
export { Fragment };
function createVNode(type, props, children) {
    const normalized = type === Fragment
        ? (Array.isArray(children) ? children : children == null ? [] : [children])
        : children;
    return Reflect.apply(h, null, [type, props, normalized]);
}
export function jsx(type, props, key) {
    const { children, ...normalized } = props;
    if (key !== undefined)
        normalized.key = key;
    return createVNode(type, normalized, children);
}
export function jsxs(type, props, key) {
    return jsx(type, props, key);
}
export function jsxDEV(type, props, key) {
    return jsx(type, props, key);
}
/** React-compatible root export used by the automatic runtime when a key
 * follows a spread prop. Vue accepts `key` through the props object. */
export function createElement(type, props = null, ...children) {
    const { children: propChild, ...normalized } = props ?? {};
    let child = propChild;
    if (children.length === 1) {
        child = children[0];
    }
    else if (children.length > 1) {
        child = children;
    }
    return createVNode(type, normalized, child);
}
