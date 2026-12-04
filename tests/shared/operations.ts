/** Operations submitted to the automation library journal. */
export const LIBRARY_OPERATION = {
  applyTemplate: 'apply-template',
  createProfile: 'create-profile',
  renameProfile: 'rename-profile',
  importProfile: 'import-profile',
  saveRecord: 'save-record',
  deleteRecord: 'delete-record',
  assignRecord: 'assign-record',
  switchProfile: 'switch-profile',
  resetProfile: 'reset-profile',
  importTemplates: 'import-templates',
} as const;
export type LibraryOperation = (typeof LIBRARY_OPERATION)[keyof typeof LIBRARY_OPERATION];
