# State-local Node Identity and Controlled Errors

Status: Accepted

## Context

　現行 `NodeId(u32)` は、一つの `SyntaxTree` 内の arena index である。同じ数値でも別 tree では別 node を指し得るため、cross-state identity には使えない。

　旧 `NODE_RESOLUTION.ja.md` では、invalid / foreign `NodeId` を panic させ、binding で例外化する方針としていた。しかし core で起きた panic を binding が常に安全に回収できるとは限らず、外部入力を受ける public API の契約としても弱い。operation replay や LLM tool input を扱う段階では、誤った state への target 適用を通常の validation failure として表現する必要がある。

## Decision

- `NodeId` の identity scope は、一つの Program State 内の一つの structure とする
- cross-state relation には `NodeId` の数値比較ではなく Provenance Model の correspondence を使う
- public API は invalid / foreign / stale / out-of-range `NodeId` を panic ではなく制御された error として返す
- binding は core error を各 runtime の exception / error value へ変換する
- `node_at` は half-open span に従い、EOF では `None` を返す
- zero-width node は通常の point lookup 対象に含めず、必要な場合は専用の query semantics を定義する

　現行実装の panic はこの decision に対する既知の gap であり、互換性を確認しながら移行する。

## Consequences

- operation target は input state への所属を検証できなければならない
- cross-state stable ID を `NodeId` へ後付けしない
- query API の「見つからない」と「入力が不正」を区別する必要がある
- core API の一部は `Option` だけでなく `Result` を返す形へ変わり得る
- binding ごとに異なる validation semantics を実装しない

## Alternatives

### Invalid ID を panic させる

　内部 invariant 違反の検出には単純だが、public input、FFI、operation replay には適さないため採用しない。

### NodeId を global stable ID にする

　parse ごとに node 集合が再構築され、move / split / merge も発生し得る。local lookup identity と cross-state correspondence を混同するため採用しない。

### すべての lookup を `Option` にする

　対象が存在しない場合と、foreign ID 等の契約違反を区別できないため採用しない。

## Related Documents

- [../PROGRAM_MODEL.ja.md](../PROGRAM_MODEL.ja.md)
- [../SOURCE_MODEL.ja.md](../SOURCE_MODEL.ja.md)
- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../PROVENANCE_MODEL.ja.md](../PROVENANCE_MODEL.ja.md)
