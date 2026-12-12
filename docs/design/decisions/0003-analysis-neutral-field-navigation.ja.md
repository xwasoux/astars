# Analysis-neutral Field Navigation

Status: Accepted

## Context

　Astars の core は、特定 analysis の意味論を持たないという Analysis-Neutral の原則を前提にする。一方、coding agent は「`hello` という関数」のような structure-based target を必要とする。さらに、`name` の意味は language grammar や node kind に依存する。core へ `find_function_by_name` 等を追加すると、特定 analysis の意味論が増え続ける。

　tree-sitter grammar は、child に `name`、`body`、`left`、`right` 等の field name を付与している。これを汎用 primitive として公開すれば、consumer が kind query、field navigation、source query を組み合わせられる。

## Decision

　tree-sitter の field name を汎用 primitive として公開し、analysis 固有の convenience API は core に追加しない。

- core は `child_by_field_name(id, field_name)` のような grammar field navigation を提供する
- `name` を他の field から特別扱いしない
- `find_by_name`、`find_function_by_name` 等の analysis-specific convenience API を core へ追加しない
- 複合 selector は consumer または将来の query layer が primitive を組み合わせて構築する
- FFI round trip を避ける価値がある汎用 primitive は Python / Node binding へ直接公開する

## Consequences

- `name` を他の field から特別扱いしないため、core は language grammar の field vocabulary を運ぶが、その domain semantics は解釈しない
- 複合 selector を consumer / 将来の query layer 側に置いたため、agent 向け selector DSL を追加する場合も core query primitive と別 layer にできる
- `child_by_field_name` を単一 child 前提で設計したため、それで不足する grammar は要求が出た時点で multi-value semantics を設計する
- FFI round trip を避ける汎用 primitive を binding へ直接公開したため、binding は同じ core query semantics を共有する

　これにより、core は language ごとの特別扱いを増やさずに、field name を使った structural target 指定を提供できるようになる。

## Alternatives

| 代替案 | 採用しなかった理由 |
| --- | --- |
| 名前検索専用 API | 短期的には便利だが、language / node kind ごとの特例を core へ持ち込む |
| DTO の subtree dump だけを使う | 表現は可能だが、単純な navigation にも大きな export と consumer 側走査が必要になる |
| tree-sitter query をそのまま public API にする | parser 固有 API が public boundary へ漏れ、将来の normalized structure にも適用できない |

## Related Documents

- [../PROGRAM_MODEL.ja.md](../PROGRAM_MODEL.ja.md)
- [../ARCHITECTURE.ja.md](../ARCHITECTURE.ja.md)
- [../../strategy/USE_CASES.ja.md](../../strategy/USE_CASES.ja.md)
