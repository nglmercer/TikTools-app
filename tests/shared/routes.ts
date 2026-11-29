/** Hash routes the app serves (the same locations `tabLocation` builds). */
export const ROUTE = {
  root: '/',
  plugins: '/#/plugins',
  settings: '/#/settings',
  settingsPlugins: '/#/settings?section=plugins',
  settingsGlobals: '/#/settings?section=globals',
  automations: '/#/automations',
  automationsCloud: '/#/automations?view=cloud',
  automationVariables: '/#/automations?view=variables',
  overlays: '/#/overlays',
  rankings: '/#/rankings',
  connections: '/#/connections',
} as const;
