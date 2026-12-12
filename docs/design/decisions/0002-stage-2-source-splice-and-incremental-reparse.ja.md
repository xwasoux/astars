# Stage 2 Source Splice and Incremental Re-parse

Status: Accepted

## Context

　Astars は、node を target にした編集結果を、再度 query・編集できる syntax structure として返すことを前提にする。例えば、関数名を変更する `replace` は、対象 node の span を新しい text に置き換えた後も、同じ source に対する query を続けられる syntax structure を返す必要がある。tree-sitter は `InputEdit` と incremental parse を提供するが、source text 自体は編集しない。

　将来の graph-native operation を待たずに検証可能な最小経路を作る一方、incremental parser reuse を node identity や provenance と誤認しない設計が必要である。

## Decision

　Stage 2 の structure-addressed edit は、次の経路を使う。

```mermaid
flowchart TD
  A["target node の span を\ninput state 上で解決する"] --> B["working source bytes へ splice を適用し、\n新しい source revision を作る"]
  B --> C["old parser tree へ InputEdit を通知する"]
  C --> D["edited old tree を渡して\nincremental re-parse する"]
  D --> E["新しい SyntaxTree と\nold/new それぞれの changed range を返す"]
```

　最小 primitive は現行の `replace(target, new_text)` とする。insert / delete は operation semantics として区別し得るが、Stage 2 の source 適用機構は replacement へ lowering できる。

　input state は破壊せず、結果は新しい state snapshot として扱う。source storage は当面連続 `Vec<u8>` とし、Piece Table 等は計測で必要性が示された時点で導入する。

## Consequences

- re-parse で新しい source revision を得るため、old / new の changed range は異なる座標系として分けて保持する
- incremental re-parse は性能目的で使うにとどめたため、parser の reuse は性能上の実装詳細であり、cross-state NodeId correspondence を保証しない
- re-parse 結果をそのまま新しい state として返すため、invalid な編集結果も parser recovery diagnostics を持つ新しい state として返し得る
- splice・`InputEdit` 通知・re-parse の 3 step を一つの operation application pipeline として扱うため、個別にではなく一体で検証する
- source storage を当面連続 `Vec<u8>` としたため、repeated editing の copy cost は当面受け入れ、benchmark なしに Piece Table を導入しない

　これにより、node を target にした編集結果を、同じ source に対して継続して query・編集できるようになる。

## Alternatives

| 代替案 | 採用しなかった理由 |
| --- | --- |
| 毎回 from-scratch parse する | 意味上は可能だが、Stage 2 で利用できる incremental parse と changed range を捨ててしまう |
| tree だけを直接変更する | source との対応を失い、Stage 2 の source-faithful editing を満たさない（graph-native edit は Stage 5 で別途扱う） |
| 最初から Piece Table を導入する | 性能問題が未計測で、Source Model と operation semantics の検証を遅らせる |

## Related Documents

- [../SOURCE_MODEL.ja.md](../SOURCE_MODEL.ja.md)
- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../ARCHITECTURE.ja.md](../ARCHITECTURE.ja.md)
- [../../strategy/ROADMAP.ja.md](../../strategy/ROADMAP.ja.md)
