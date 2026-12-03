import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';

export function cloneDesign(design: WidgetStyle): WidgetStyle {
  return JSON.parse(JSON.stringify(design)) as WidgetStyle;
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

/**
 * Bounded undo/redo command history over immutable snapshots. `commit`
 * records the state before a mutation; `undo`/`redo` swap the current state
 * with the nearest snapshot and return it (null when empty). Local
 * replacement for the vendored universal-editor history, with the same
 * semantics the design editor relies on.
 */
export class EditorHistory<T = WidgetStyle> {
  private readonly capacity: number;
  private past: T[] = [];
  private future: T[] = [];

  constructor(capacity = 50) {
    if (!Number.isInteger(capacity) || capacity < 1) throw new Error('INVALID_CAPACITY');
    this.capacity = capacity;
  }

  get canUndo(): boolean {
    return this.past.length > 0;
  }

  get canRedo(): boolean {
    return this.future.length > 0;
  }

  get depth(): number {
    return this.past.length;
  }

  commit(before: T): void {
    this.past.push(clone(before));
    if (this.past.length > this.capacity) this.past.shift();
    this.future.length = 0;
  }

  undo(current: T): T | null {
    if (!this.canUndo) return null;
    this.future.push(clone(current));
    return this.past.pop() ?? null;
  }

  redo(current: T): T | null {
    if (!this.canRedo) return null;
    this.past.push(clone(current));
    return this.future.pop() ?? null;
  }
}
