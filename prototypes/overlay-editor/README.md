# Editor variant prototypes (temporary)

Disposable mockups to choose a component layout before building it for real.
Delete this folder once the variant is implemented.

## Run

```bash
bunx vite --config prototypes/overlay-editor/vite.config.ts
# → http://127.0.0.1:5174/
```

## Files (4)

| File | What it is |
|---|---|
| `src/App.vue` | Page: one `VariantFrame` per variant |
| `src/VariantFrame.vue` | Generic frame — title + one-line note + slot. Reuse for any component |
| `src/EditorPaneDemo.vue` | The example component; `variant` prop (`b1` \| `b2` \| `b3`) switches tabs/layout |
| `vite.config.ts`, `index.html`, `src/main.ts` | Minimal Vite shell (Vue only) |

## Propose a new variant (any component)

1. Add a `variant` value/branch in the demo component — only the layout differs
   (tab style, split, toolbar position, sizes); content and behavior stay shared.
2. Wrap it in `VariantFrame` with a one-line note in `App.vue`.
3. Keep the rules: fixed control sizes (hover never resizes), no repeated labels,
   delete affordances red on hover only, forms stack in one column at narrow widths.
4. Verify it compiles (`curl http://127.0.0.1:5174/` → 200), pick a winner,
   implement it in the app with real components, delete this folder.
