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
