
### BaseTabs.vue

[Código fuente](https://github.com/RemakeLive/TikTools-app/blob/remake/src/web/shared/ui/tabs/BaseTabs.vue)

| Propiedad | Tipo | Presencia | Predeterminado |
| --- | --- | --- | --- |
| `tabs` | `readonly TabOption<T>[]` | Obligatoria | `—` |
| `label` | `string` | Opcional | `undefined` |
| `collapseUnselectedLabels` | `boolean` | Opcional | `false` |
| `listEnd` | `boolean` | Opcional | `false` |

Eventos propios (los atributos de control nativo se reenvían según el componente):

Sin eventos propios declarados.

Modelos:

- `modelValue`: `T`, `{ required: true }`

Slots: `bar`, `default { value: model }`.

### BaseToolbar.vue

[Código fuente](https://github.com/RemakeLive/TikTools-app/blob/remake/src/web/shared/ui/toolbar/BaseToolbar.vue)

| Propiedad | Tipo | Presencia | Predeterminado |
| --- | --- | --- | --- |
| `orientation` | `'horizontal' &#124; 'vertical'` | Opcional | `'horizontal'` |

Eventos propios (los atributos de control nativo se reenvían según el componente):

Sin eventos propios declarados.

Modelos:

Sin v-model propio.

Slots: `default`.
