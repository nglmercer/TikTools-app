
### BasePanel.vue

[Código fuente](https://github.com/nglmercer/TikTools-app/blob/remake/src/web/shared/ui/panel/BasePanel.vue)

| Propiedad | Tipo | Presencia | Predeterminado |
| --- | --- | --- | --- |
| `title` | `string` | Obligatoria | `—` |
| `subtitle` | `string` | Opcional | `undefined` |
| `flush` | `boolean` | Opcional | `false` |
| `headerLayout` | `'auto' &#124; 'inline' &#124; 'stacked'` | Opcional | `undefined` |

Eventos propios (los atributos de control nativo se reenvían según el componente):

Sin eventos propios declarados.

Modelos:

Sin v-model propio.

Slots: `leading`, `status`, `subtitle`, `actions`, `default`, `footer`.

### OverlayLibraryPreview.vue

[Código fuente](https://github.com/nglmercer/TikTools-app/blob/remake/src/web/widgets/overlay-cloud/ui/OverlayLibraryPreview.vue)

| Propiedad | Tipo | Presencia | Predeterminado |
| --- | --- | --- | --- |
| `kind` | `OverlayKind` | Obligatoria | `—` |
| `design` | `WidgetStyle` | Opcional | `undefined` |
| `label` | `string` | Obligatoria | `—` |

Eventos propios (los atributos de control nativo se reenvían según el componente):

Sin eventos propios declarados.

Modelos:

Sin v-model propio.

Slots: —.
