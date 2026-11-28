import { onBeforeUnmount, onMounted, type Ref } from 'vue';
import { registerGuideActions, type GuidePrepareHandlers } from './guide-actions.ts';

/**
 * Registers a page's guide preparation handlers while it is mounted.
 *
 * `owner` is the page's scope element: when given, the handlers only answer
 * guides started inside it, so two mounted instances never collide. The undo
 * returned by `registerGuideActions` runs before unmount.
 */
export function useGuideActions(
  scope: string,
  handlers: GuidePrepareHandlers,
  owner?: Readonly<Ref<HTMLElement | null>>,
): void {
  let unregister: (() => void) | undefined;
  onMounted(() => {
    unregister = registerGuideActions(scope, handlers, owner?.value ?? undefined);
  });
  onBeforeUnmount(() => {
    unregister?.();
    unregister = undefined;
  });
}
