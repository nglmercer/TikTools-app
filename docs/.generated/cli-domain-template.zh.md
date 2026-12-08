| 命令 | 摘要 |
| --- | --- |
| `tiktools template import [<file>] [--from-catalog id] [--param k=v]... [--event-name n] [--action-name n] [--dry-run] [--no-save] [--disabled]` | 将模板导入为自动化规则 |
| `tiktools template export --event <id> --out <file> [--title t] [--id template-id]` | 将事件规则导出为模板 |
| `tiktools template list` | 列出模板库中的模板 |
| `tiktools template delete <template-id>` | 删除模板 **破坏性** |
| `tiktools template profile-import <file> [--param k=v]... [--dry-run] [--no-save] [--disabled]` | 导入完整的自动化配置文件 |
| `tiktools template profile-export --out <file> [--name n]` | 导出自动化配置文件 |
