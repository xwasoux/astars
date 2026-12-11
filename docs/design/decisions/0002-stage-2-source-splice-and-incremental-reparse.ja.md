# Stage 2 Source Splice and Incremental Re-parse

Status: Accepted

## Context

　Stage 2 では、node を target にして source を編集し、編集後も query 可能な syntax structure を返す必要がある。tree-sitter は `InputEdit` と incremental parse を提供するが、source text 自体は編集しない。

　将来の graph-native operation を待たずに検証可能な最小経路を作る一方、incremental parser reuse を node identity や provenance と誤認しない設計が必要である。

## Decision

　Stage 2 の structure-addressed edit は、次の経路を使う。

1. target node の span を input state 上で解決する
2. working source bytes へ splice を適用し、新しい source revision を作る
3. old parser tree へ `InputEdit` を通知する
4. edited old tree を渡して incremental re-parse する
5. 新しい `SyntaxTree` と old / new それぞれの changed range を返す

　最小 primitive は現行の `replace(target, new_text)` とする。insert / delete は operation semantics として区別し得るが、Stage 2 の source 適用機構は replacement へ lowering できる。

　input state は破壊せず、結果は新しい state snapshot として扱う。source storage は当面連続 `Vec<u8>` とし、Piece Table 等は計測で必要性が示された時点で導入する。

## Consequences

- old / new changed range は異なる Source Revision の座標なので分けて保持する
- parser incremental reuse は性能上の実装詳細であり、cross-state NodeId correspondence を保証しない
- invalid な編集結果も、parser recovery diagnostics を持つ新しい state として返し得る
- source splice、parser notification、re-parse を一つの operation application pipeline として検証する
- repeated editing の copy cost は当面受け入れ、benchmark なしに Piece Table を導入しない

## Alternatives

### 毎回 from-scratch parse する

　意味上は可能だが、Stage 2 で利用できる incremental parse と changed range を捨てるため、標準経路にはしない。結果の意味論は incremental parse へ依存させない。

### Tree だけを直接変更する

　source との対応を失い、Stage 2 の source-faithful editing を満たさないため採用しない。graph-native edit は Stage 5 で別途扱う。

### 最初から Piece Table を導入する

　性能問題が未計測で、Source Model と operation semantics の検証を遅らせるため採用しない。

## Related Documents

- [../SOURCE_MODEL.ja.md](../SOURCE_MODEL.ja.md)
- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../ARCHITECTURE.ja.md](../ARCHITECTURE.ja.md)
- [../../strategy/ROADMAP.ja.md](../../strategy/ROADMAP.ja.md)
