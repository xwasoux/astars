# State-local Node Identity and Controlled Errors

Status: Accepted

## Context

　Astars は、operation を適用した結果の `NodeId` を、coding agent や LLM tool が後続の操作の target として保持し続けることを前提にする。しかし現行 `NodeId(u32)` は、一つの `SyntaxTree` 内の arena index でしかない。例えば、`replace` 適用後に生成された新しい `SyntaxTree` に対して、適用前の `SyntaxTree` から得た `NodeId` を使うと、意図した node ではなく別の node、または存在しない node を指してしまう。同じ数値でも別 tree では別 node を指し得るため、cross-state identity には使えない。

　それまでは、invalid / foreign `NodeId` を panic させ、binding で例外化する方針を採っていた。しかし core で起きた panic を binding が常に安全に回収できるとは限らず、外部入力を受ける public API の契約としても弱い。operation replay や LLM tool input を扱う段階では、誤った state への target 適用を通常の validation failure として表現する必要がある。

## Decision

　`NodeId` の identity を state 内 local に限定し、不正な使用は panic ではなく制御された error として扱う。

- `NodeId` の identity scope は、一つの [Program State](../PROGRAM_MODEL.ja.md) 内の一つの structure とする
- cross-state relation には `NodeId` の数値比較ではなく [Provenance Model](../PROVENANCE_MODEL.ja.md) の correspondence を使う
- public API は invalid / foreign / stale / out-of-range `NodeId` を panic ではなく制御された error として返す
- binding は core error を各 runtime の exception / error value へ変換する
- `node_at` は half-open span に従い、EOF では `None` を返す
- zero-width node は通常の point lookup 対象に含めず、必要な場合は専用の query semantics を定義する

　現行実装の panic はこの decision に対する既知の gap であり、互換性を確認しながら移行する。

## Consequences

- identity scope を state 内 local に限定したため、operation target は入力 state への所属を検証できなければならない
- cross-state relation の根拠を Provenance Model の correspondence に一本化したため、cross-state stable ID を `NodeId` へ後付けしない
- invalid / foreign 等を制御された error として返すようにしたため、query API は「見つからない」と「入力が不正」を区別する必要がある
- 制御された error を表現するため、core API の一部は `Option` だけでなく `Result` を返す形へ変わり得る
- binding は core error をそのまま exception / error value へ変換するため、binding ごとに異なる validation semantics を実装しない

　これにより、coding agent や LLM tool が別 state の `NodeId` を誤って使っても、panic ではなく通常の error として検知できるようになる。

## Alternatives

| 代替案 | 採用しなかった理由 |
| --- | --- |
| Invalid ID を panic させる | 内部 invariant 違反の検出には単純だが、public input、FFI、operation replay には適さない |
| `NodeId` を global stable ID にする | parse ごとに node 集合が再構築され、move / split / merge も発生し得るため、local lookup identity と cross-state correspondence を混同する |
| すべての lookup を `Option` にする | 対象が存在しない場合と、foreign ID 等の契約違反を区別できない |

## Related Documents

- [../PROGRAM_MODEL.ja.md](../PROGRAM_MODEL.ja.md)
- [../SOURCE_MODEL.ja.md](../SOURCE_MODEL.ja.md)
- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../PROVENANCE_MODEL.ja.md](../PROVENANCE_MODEL.ja.md)
