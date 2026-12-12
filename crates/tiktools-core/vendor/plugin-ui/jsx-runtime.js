/** Vue JSX runtime for install-time-lowered plugin components. */
import { Fragment, h } from '../vue.js';
export { Fragment };
export function jsx(type, props, key) {
    const children = props.children;
    delete props.children;
    if (key !== undefined) {
        props.key = key;
    }
    return Reflect.apply(h, null, [type, props, children]);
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
    const normalized = { ...props };
    let child = normalized.children;
    if (children.length === 1) {
        child = children[0];
    }
    else if (children.length > 1) {
        child = children;
    }
    delete normalized.children;
    return Reflect.apply(h, null, [type, normalized, child]);
}
