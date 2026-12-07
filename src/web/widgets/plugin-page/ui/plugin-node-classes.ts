/** Class-name contract shared by host-rendered plugin nodes and browser tests. */
export const PLUGIN_NODE_CLASSES = {
  text: 'ui-plugin-node-text',
  copy: 'ui-plugin-node-copy',
  status: 'ui-plugin-node-status',
  statusOk: 'ui-plugin-node-status-ok',
  statusError: 'ui-plugin-node-status-error',
} as const;
