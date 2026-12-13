# Stage 3 Minimum Operation Set: Delete and Relative Insertion

Status: Proposed

## Context

　[戦略](../../STRATEGY.ja.md) の A・B（pruning）と F（相対挿入）を、Stage 3 の操作値でどう表現するかを検討する。Stage 2 では `replace(target, "")` で対象範囲を削除できる。ここで提案するのは、削除を独立した操作種別として扱い、挿入位置をノードの前後として指定できるようにすることである。

## Decision

　Stage 3 として `delete` と `insert_before` / `insert_after` を追加する。target は `replace` と同じ State-local NodeId を使い、structural address（kind / field 等）による解決はこの ADR の範囲外とする。

- `delete(NodeId) -> EditResult`: target を空 bytes で置換する。`replace(target, "")` と結果は同じだが、operation kind を区別するため専用 API にする
- `insert_before` / `insert_after(NodeId, &str) -> EditResult`: target の span 境界へ text を zero-width insertion として挿入する。Stage 2 と同じ source splice backend を使う

　indentation や改行の補完は呼び出し側の責務とし、この ADR では扱わない。

　`move` はこの提案の対象外とし、Stage 3 の利用シナリオで必要性が確認された時点で別 ADR とする。

## Consequences

- 採用した場合、結果と操作種別の関連を記録する必要が生まれる
- insert 系が Stage 2 の source splice backend 止まりで parent / child relation を直接編集しないため、Stage 5 の graph-native operation へ移行する際に再設計し得る
- `delete` の結果が `replace(target, "")` と同じであるため、実装は `replace` の sugar として追加でき、API 表面積の増加は小さい

　この案は操作種別と挿入位置の候補を示す。保存形式、入力 state の照合、replay の同一性は Stage 3 の検証で別途決める。

## Alternatives

| 代替案 | 採用しなかった理由 |
| --- | --- |
| `replace(target, "")` を delete の代わりに使う | operation kind が provenance に残らない |
| insert 系を parent / child relation として実装する | Stage 3 は source splice backend のみを前提にするため見送る（Stage 5 で検討する） |
| move も同時に決定する | 現行 scenario に必要性の根拠がない |

## Related Documents

- [編集操作](../../DESIGN.ja.md#編集操作)
- [戦略](../../STRATEGY.ja.md)
- [0002-stage-2-source-splice-and-incremental-reparse.ja.md](0002-stage-2-source-splice-and-incremental-reparse.ja.md)
