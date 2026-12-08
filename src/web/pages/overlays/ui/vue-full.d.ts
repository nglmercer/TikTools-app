declare module 'vue/dist/vue.esm-browser.prod.js' {
  export interface FullVuePreviewApp {
    unmount: () => void;
  }

  export function createApp(
    root: Record<string, unknown>,
    rootProps?: Record<string, unknown>,
  ): { mount: (el: HTMLElement) => unknown; unmount: () => void };
}
