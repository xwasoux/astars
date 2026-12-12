# Independent Source Diff Is Inferred Correspondence

Status: Accepted

## Context

　Astars の Provenance Model は、state 間の派生関係を記録し、consumer がその派生の確からしさを区別できることを前提にする。`replace` のような既知 operation で繋がった state と、git の前後 revision のように独立して与えられた二 source では、利用できる根拠が異なる。現行 `diff_with` は line-based Myers diff を `InputEdit` 列へ変換し、tree-sitter の changed range を得ることで added / removed / unchanged 相当を近似している。

　この方法は rename、move、modify、split、merge の node correspondence を推定しない。既知 operation の lineage として扱うと、将来の [Provenance Model](../PROVENANCE_MODEL.ja.md) で誤った確実性を与える。

## Decision

　独立した二 source 間の比較結果を、known operation の lineage とは区別して扱う。

- 独立した二 state の比較は、既知 operation による lineage ではなく inferred diff として扱う
- 現行 `diff_with` は Stage 2 の textual approximation であり、Provenance Graph の根拠にはしない
- line diff の各 hunk を byte range へ変換し、後方から `InputEdit` を適用して一度 re-parse する現行方式を維持する
- old / new node の分類は changed range との span overlap に限定する
- `NodeId` 同士の対応、rename / move / modify 等を返さない
- 将来の structural matching は evidence、algorithm、confidence を持つ inferred correspondence として追加する

## Consequences

- `diff_with` を inferred diff に留め、既存の `replace` 等と型を分けなかったため、同じ `EditResult` を返す現行 API には意味上の曖昧さが残る
- old / new node の分類を changed range との span overlap に限定したため、`unchanged` は identity ではなく「changed range と重ならない」という限定的な query になる
- inferred correspondence を known lineage と区別する decision のため、GumTree 等を導入しても推定結果を known lineage へ昇格させない
- diff algorithm の選択を inferred correspondence 側に閉じたため、差し替えても Program State / Operation の identity contract は変えない

　これにより、consumer は known operation による確実な派生と、独立 source から推定した diff を区別して扱えるようになる。

## Alternatives

| 代替案 | 採用しなかった理由 |
| --- | --- |
| `diff_with` を既知 operation 列として記録する | text hunk は一つの変換手順にはなるが、実際の編集履歴や node 由来を証明しない |
| Added/Removed/Unchanged enum を core へ固定する | 現行近似だけを最終的な structural relation に見せてしまう（relation vocabulary は Provenance Model 側で発展させる） |
| 直ちに GumTree 相当を実装する | Stage 2 の検証範囲を超える（まず known lineage と inferred correspondence の境界を固定する） |

## Related Documents

- [../OPERATION_MODEL.ja.md](../OPERATION_MODEL.ja.md)
- [../PROVENANCE_MODEL.ja.md](../PROVENANCE_MODEL.ja.md)
- [../SOURCE_MODEL.ja.md](../SOURCE_MODEL.ja.md)
- [../../strategy/ROADMAP.ja.md](../../strategy/ROADMAP.ja.md)
