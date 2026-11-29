import { onBeforeUnmount, ref, type Ref } from 'vue';
import { useAnchoredPosition } from '@/shared/lib/use-anchored-position.ts';

const HOVER_DELAY_MS = 250;

/**
 * State machine behind a floating preview that belongs to one of several anchor cards.
 * Fine pointers open it after a short hover and close it on leave; touch toggles it on tap.
 * Escape, and (on touch) a press outside the cards and the panel, close it. A single floating
 * panel anchors to the active card and repositions on scroll and resize. The caller owns the panel's
 * element (a template ref) and passes it in.
 */
export function useHoverPreview<Key>(floatingElement: Readonly<Ref<HTMLElement | null>>) {
  const canHover = typeof window !== 'undefined' && window.matchMedia('(hover: hover) and (pointer: fine)').matches;
  const activeKey = ref<Key | null>(null);
  const open = ref(false);
  const anchorElement = ref<HTMLElement | null>(null);
  const cardElements = new Map<Key, HTMLElement>();
  let hoverTimer: ReturnType<typeof setTimeout> | null = null;
  const { style: floatingStyle } = useAnchoredPosition(anchorElement, floatingElement, open, {
    placement: 'bottom-start',
    offset: 8,
  });

  /** Function ref for each card: remembers its element so the panel can anchor to it. */
  function collectCard(key: Key, element: unknown): void {
    if (element instanceof HTMLElement) cardElements.set(key, element);
    else cardElements.delete(key);
  }

  function activate(key: Key): void {
    anchorElement.value = cardElements.get(key) ?? null;
    activeKey.value = key;
    open.value = true;
  }

  function cancelHover(): void {
    if (hoverTimer) clearTimeout(hoverTimer);
    hoverTimer = null;
  }

  function close(): void {
    cancelHover();
    open.value = false;
    activeKey.value = null;
  }

  function onEnter(key: Key): void {
    if (!canHover) return;
    cancelHover();
    hoverTimer = setTimeout(() => activate(key), HOVER_DELAY_MS);
  }

  function onLeave(): void {
    if (!canHover) return;
    close();
  }

  function onTap(key: Key): void {
    if (canHover) return;
    if (activeKey.value === key && open.value) close();
    else activate(key);
  }

  function onDocumentClick(event: MouseEvent): void {
    if (canHover || !open.value) return;
    const target = event.target;
    if (!(target instanceof Node)) return;
    if (floatingElement.value?.contains(target)) return;
    if ([...cardElements.values()].some((element) => element.contains(target))) return;
    close();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') close();
  }

  document.addEventListener('mousedown', onDocumentClick);
  document.addEventListener('keydown', onKeydown);
  onBeforeUnmount(() => {
    cancelHover();
    document.removeEventListener('mousedown', onDocumentClick);
    document.removeEventListener('keydown', onKeydown);
  });

  return { activeKey, open, floatingStyle, collectCard, onEnter, onLeave, onTap };
}
