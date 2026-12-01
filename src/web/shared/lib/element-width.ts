import { onBeforeUnmount, readonly, ref, watch, type Ref } from 'vue';

export function useElementWidth(element: Readonly<Ref<HTMLElement | null>>): Ref<number> {
  const width = ref(0);
  let observer: ResizeObserver | undefined;
  const stop = watch(
    element,
    (el) => {
      observer?.disconnect();
      observer = undefined;
      width.value = el?.getBoundingClientRect().width ?? 0;
      if (!el || typeof ResizeObserver !== 'function') return;
      observer = new ResizeObserver((entries) => {
        const entry = entries[0];
        if (entry) width.value = entry.contentRect.width;
      });
      observer.observe(el);
    },
    { immediate: true },
  );
  onBeforeUnmount(() => {
    stop();
    observer?.disconnect();
  });
  return readonly(width);
}
