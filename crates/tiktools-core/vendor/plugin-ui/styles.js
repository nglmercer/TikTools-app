import { PLUGIN_UI_UTILITY_CSS } from "./utility.generated.js";
/** Injects the plugin UI kit's compiled utility stylesheet once per document. */
export function ensurePluginUiUtilityStyles() {
    if (document.getElementById('tiktools-plugin-ui-utilitycss'))
        return;
    const style = document.createElement('style');
    style.id = 'tiktools-plugin-ui-utilitycss';
    style.textContent = PLUGIN_UI_UTILITY_CSS;
    document.head.append(style);
}
