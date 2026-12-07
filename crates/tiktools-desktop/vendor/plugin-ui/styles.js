import { PLUGIN_UI_UTILITY_CSS } from "./utility.generated.js";
/** Injects the Rust-compiled utility stylesheet once into the isolated plugin
 * document. The kit and tour share the same artifact so neither needs a
 * hand-written component stylesheet or network access. */
export function ensurePluginUiUtilityStyles() {
    if (document.getElementById('tiktools-plugin-ui-utilitycss'))
        return;
    const style = document.createElement('style');
    style.id = 'tiktools-plugin-ui-utilitycss';
    style.textContent = PLUGIN_UI_UTILITY_CSS;
    document.head.append(style);
}
