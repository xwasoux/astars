# Stage 3 Minimum Operation Set: Delete and Relative Insertion

Status: Proposed

## Context

　OPERATION_MODEL.ja.md の Open Questions に「Stage 3 の最小 operation 集合を何にするか」が残っている。現在実装済みの operation は `replace` のみで、USE_CASES.ja.md の Scenario A/B（pruning）と Scenario F（relative insertion）を実演できない。

## Decision

　Stage 3 として `delete` と `insert_before` / `insert_after` を追加する。target は `replace` と同じ State-local NodeId を使い、structural address（kind / field 等）による解決はこの ADR の範囲外とする。

- `delete(NodeId) -> EditResult`: target を空 bytes で置換する。`replace(target, "")` と結果は同じだが、operation kind を区別するため専用 API にする
- `insert_before` / `insert_after(NodeId, &str) -> EditResult`: target の span 境界へ text を zero-width insertion として挿入する。Stage 2 と同じ source splice backend を使う

　indentation や改行の補完は呼び出し側の責務とし、この ADR では扱わない。

　`move` は USE_CASES.ja.md のどの scenario にも現れないため追加しない。必要性が確認された時点で別 ADR とする。

## Consequences

- `EditResult` は operation kind を記録する必要が生まれる（PROVENANCE_MODEL の検討事項）
- insert 系は parent / child 構造を変えないため、Stage 5 の graph-native operation へ移行する際に再設計し得る
- `delete` は `replace` の sugar であり、API 表面積の増加は小さい

## Alternatives

### `replace(target, "")` を delete の代わりに使う

　operation kind が provenance に残らないため採用しない。

### insert 系を parent / child relation として実装する

　Stage 3 は source splice backend のみを前提にするため見送る。Stage 5 で検討する。

### move も同時に決定する

　現行 scenario に必要性の根拠がないため見送る。

## Related Documents

- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../../strategy/USE_CASES.ja.md](../../strategy/USE_CASES.ja.md)
- [0002-stage-2-source-splice-and-incremental-reparse.ja.md](0002-stage-2-source-splice-and-incremental-reparse.ja.md)
