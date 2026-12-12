
### CollectionToolbar.vue

[源代码](https://github.com/RemakeLive/TikTools-app/blob/remake/src/web/shared/ui/collection-toolbar/CollectionToolbar.vue)

| 属性 | 类型 | 是否必需 | 默认值 |
| --- | --- | --- | --- |
| `label` | `string` | 必需 | `—` |
| `count` | `string` | 可选 | `undefined` |

组件自身的事件（原生控件属性按组件约定透传）:

未声明组件自身的事件。

模型:

没有组件自身的 v-model。

Slots: `search`, `default`, `actions`.

### BaseCheckbox.vue

[源代码](https://github.com/RemakeLive/TikTools-app/blob/remake/src/web/shared/ui/checkbox/BaseCheckbox.vue)

| 属性 | 类型 | 是否必需 | 默认值 |
| --- | --- | --- | --- |
| `disabled` | `boolean` | 可选 | `false` |
| `indeterminate` | `boolean` | 可选 | `false` |

组件自身的事件（原生控件属性按组件约定透传）:

未声明组件自身的事件。

模型:

- `modelValue`: `boolean`, `{ default: false }`

Slots: `default`.
