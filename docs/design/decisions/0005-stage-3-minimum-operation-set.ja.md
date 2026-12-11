# Stage 3 Minimum Operation Set: Delete and Relative Insertion

Status: Proposed

## Context

OPERATION_MODEL.ja.mdのOpen Questionsに「Stage 3の最小operation集合を何にするか」が残っている。現在実装済みのoperationは`replace`のみで、USE_CASES.ja.mdのScenario A/B(pruning)とScenario F(relative insertion)を実演できない。

## Decision

Stage 3として`delete`と`insert_before` / `insert_after`を追加する。targetは`replace`と同じState-local NodeIdを使い、structural address(kind / field等)による解決はこのADRの範囲外とする。

- `delete(NodeId) -> EditResult`: targetを空bytesで置換する。`replace(target, "")`と結果は同じだが、operation kindを区別するため専用APIにする
- `insert_before` / `insert_after(NodeId, &str) -> EditResult`: targetのspan境界へtextをzero-width insertionとして挿入する。Stage 2と同じsource splice backendを使う

indentationや改行の補完は呼び出し側の責務とし、このADRでは扱わない。

`move`はUSE_CASES.ja.mdのどのscenarioにも現れないため追加しない。必要性が確認された時点で別ADRとする。

## Consequences

- `EditResult`はoperation kindを記録する必要が生まれる(PROVENANCE_MODELの検討事項)
- insert系はparent / child構造を変えないため、Stage 5のgraph-native operationへ移行する際に再設計し得る
- `delete`は`replace`のsugarであり、API表面積の増加は小さい

## Alternatives

### `replace(target, "")`をdeleteの代わりに使う

operation kindがprovenanceに残らないため採用しない。

### insert系をparent / child relationとして実装する

Stage 3はsource splice backendのみを前提にするため見送る。Stage 5で検討する。

### moveも同時に決定する

現行scenarioに必要性の根拠がないため見送る。

## Related Documents

- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../../strategy/USE_CASES.ja.md](../../strategy/USE_CASES.ja.md)
- [0002-stage-2-source-splice-and-incremental-reparse.ja.md](0002-stage-2-source-splice-and-incremental-reparse.ja.md)
