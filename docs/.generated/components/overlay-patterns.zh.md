
### BasePanel.vue

[源代码](https://github.com/nglmercer/TikTools-app/blob/remake/src/web/shared/ui/panel/BasePanel.vue)

| 属性 | 类型 | 是否必需 | 默认值 |
| --- | --- | --- | --- |
| `title` | `string` | 必需 | `—` |
| `subtitle` | `string` | 可选 | `undefined` |
| `flush` | `boolean` | 可选 | `false` |
| `headerLayout` | `'auto' &#124; 'inline' &#124; 'stacked'` | 可选 | `undefined` |

组件自身的事件（原生控件属性按组件约定透传）:

未声明组件自身的事件。

模型:

没有组件自身的 v-model。

Slots: `leading`, `status`, `subtitle`, `actions`, `default`, `footer`.

### OverlayLibraryPreview.vue

[源代码](https://github.com/nglmercer/TikTools-app/blob/remake/src/web/widgets/overlay-cloud/ui/OverlayLibraryPreview.vue)

| 属性 | 类型 | 是否必需 | 默认值 |
| --- | --- | --- | --- |
| `kind` | `OverlayKind` | 必需 | `—` |
| `design` | `WidgetStyle` | 可选 | `undefined` |
| `label` | `string` | 必需 | `—` |

组件自身的事件（原生控件属性按组件约定透传）:

未声明组件自身的事件。

模型:

没有组件自身的 v-model。

Slots: —.
