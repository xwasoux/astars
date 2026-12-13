# Astars の設計

　この文書は公開 API の現行挙動、合意済みの設計契約、コンポーネントの責務の正本とする。将来モデルと未決事項は未実装の設計として示す。個々の提案・採否・理由は [ADR](design/decisions/README.md)、段階の完了条件は [戦略](STRATEGY.ja.md)、実証状況は [開発](DEVELOPMENT.ja.md) を参照する。

## プログラム状態

　Program State は言語、ソース表現、構造、両者の対応、診断、由来をまとめた論理的な snapshot とする。編集中の状態では source へ投影できない場合があり、独立に取得したソースには lineage がない場合もある。編集は入力を保持して新しい状態を作る。内部の共有や copy-on-write はこの契約を維持する範囲で選べる。

　現行の `SyntaxTree` は tree-sitter CST をほぼ1対1で写した arena と、working source bytes、incremental parse 用の parser tree を保持する。parser 固有型は公開しない。正規化 AST と編集可能な program graph は将来の構造層であり、現行の arena とは区別する。層をまたぐ対応は多対多になり得るため、同じ整数 ID や単一の covering span で代表させない。

### ノードの識別

　現行の `NodeId` は一つの木の arena 内で有効な添字である。別の木の ID が範囲内なら無関係なノードを指し得て、範囲外なら panic し得る。[ADR 0001](design/decisions/0001-state-local-node-identity-and-controlled-errors.ja.md) の採用済み契約では、所属する state と構造層を識別し、foreign・stale・範囲外の入力を制御されたエラーとして扱う。異なる state のノードは [対応関係](#派生と対応関係) で結ぶ。この入力検証は未実装である。

　kind、親子関係、field、ソース位置から対象を調べられる。`child_by_field_name` は grammar の field を汎用的に参照し、識別子名の検索は kind、field、source の組み合わせで行う。複数候補の解消は別の契約として扱う。[ADR 0003](design/decisions/0003-analysis-neutral-field-navigation.ja.md)

### 不完全な状態

　操作が適用できること、ソースへ投影できること、parser が構文エラーを報告することは別々に扱う。現行の診断は tree-sitter の `ERROR` / `MISSING` から得る。診断が空でも意味的妥当性までは保証しない。将来の編集グラフでは、削除済み要素や未投影の要素を表現し、既知の操作で生じた欠落と parser recovery が推定した情報を区別する。外部から得た評価結果は state に関連づけられるが、その解釈は downstream が担う。

## ソースと座標

　座標は parser に渡した working source bytes の revision に属する。`parse_bytes` は入力 bytes を保持し、invalid UTF-8 も受け付ける。`parse_file` は指定 encoding から UTF-8 に変換した後の bytes を座標の基準にする。元ファイルの bytes、encoding、decode 時の異常、変換前後の offset 対応は現在保持していない。

- `ByteSpan` は半開区間 `[start, end)` とし、`0 <= start <= end <= len` を満たす。
- `Point` は0始まりの行と byte column とする。LF で次の行に進み、CRLF の CR はその行の byte に含む。`node_at` は EOF やその先で `None` を返し、ゼロ幅ノードは通常の point lookup の対象外とする。`point_at` の範囲外入力には現在 panic の可能性がある。
- `source_of` はノード範囲の lossy UTF-8 text view である。root の span が先頭の空行などを含まない場合があり、全 working bytes を取得する公開 API はない。text の文字位置を byte offset として使わない。
- 診断にはゼロ幅の位置があり得る。将来の未投影ノードはソース範囲の欠如として表現する。正規化されたノードの由来が不連続なら、複数の範囲を使う。削除済みのソースは元 revision を参照する。

## 編集操作

### 現行の編集と差分

　`replace(target, text)` は target の span を解決し、`old[..start] + replacement + old[end..]` を新しいソースとする。範囲外の bytes と入力の木を保持し、incremental re-parse 後の木を返す。空文字列を指定したときは [ソース削除の契約](#ソース削除の契約) に従う。[ADR 0002](design/decisions/0002-stage-2-source-splice-and-incremental-reparse.ja.md)

　`EditResult` は新しい木を公開し、変更範囲は内部に保持する。`unchanged_in` は旧側の範囲、`EditResult::unchanged` は新側の範囲との重なりを調べる。置換時の旧側は指定した編集範囲、新側は再解析から得た changed range である。どちらもノードの同一性、構造の対応、意味的な影響範囲を保証しない。範囲そのものを取得する公開 API はない。

　独立ソース間の `diff_with` は行 diff の hunk を後ろから `InputEdit` として適用し、再解析後の木を返す。旧側は hunk の範囲、新側は parser の changed range に基づく近似である。由来の分からないソース間の差分として扱い、既知の操作履歴へ変換しない。[ADR 0004](design/decisions/0004-independent-source-diff-is-inferred.ja.md)

### ソース削除の契約

　入力木 `T` が保持する working source bytes を `B` とする。対象ノードは `T` に属し、その span `[start, end)` は同じ revision 上で `0 <= start <= end <= len(B)` を満たす。構造上の指定から意図したノードを解決できたことは、splice の正しさとは独立に確認する。

```text
delete_bytes(B, start, end) = B[0:start] + B[end:len(B)]
```

　削除後の working bytes は参照式の結果と一致し、入力木からは引き続き元の bytes と同じ構造を観測できる。空範囲の削除では bytes は変わらない。改行・字下げ・コメント・区切り文字は、指定した span に含まれる部分だけを削除する。結果が構文不完全でも、回復木と診断を観測できる。診断の文言や個数、回復木の具体形は parser に依存する。

### 操作値と再生

　将来の操作値には、操作種別、入力 state の参照、対象、payload、前提条件を持たせる。対象は state 内のノード、ノードとの相対位置、構造条件などで表現できる。適用前に所属、存在、一意性、範囲、payload、前提条件を検証する。検証失敗時は入力を保持し、制御された結果を返す。適用できた場合は操作、解決済み対象、結果 state、診断、投影状態を関連づける。

　最小の操作集合と相対挿入の案は [ADR 0005](design/decisions/0005-stage-3-minimum-operation-set.ja.md) を参照する。提案の採否は ADR に記録し、有効な契約は採用後にこの節へ反映する。

　再生には入力の照合、対象の再解決、前提の検証、適用と投影の決定性が必要となる。tree-local な整数 ID だけでは再生の根拠にならない。入力をどう識別するか、bytes・構造・診断のどこまでを結果の同一性とするか、serialization をいつ安定化するかは未決定。まず各操作が直前の結果を入力にする順次適用を扱い、独立 batch、競合検出、逆操作、transaction は必要に応じて検討する。

### グラフ編集とソース投影

　将来のグラフ操作は node や edge、親子・兄弟関係を変更し、部分木や未投影の要素も扱う。適用とソース投影は別の結果として扱い、投影が不能でも state と operation record を保持する。元の整形やコメントを保持する範囲、生成するソースの規則、欠落を placeholder・overlay・別の graph のどれで表すかは未決定である。

## 派生と対応関係

　将来の provenance graph は state と操作の適用イベントを `入力 state → 操作 → 結果 state` で結ぶ DAG とする。内容が元に戻っても新しい snapshot を記録する。state の同一性と内容の一致、操作値の一致と適用イベントの同一性を区別する。親は直前の入力、origin は分析の起点、branch は同じ状態を起点とする独立した経路である。最初は single-parent lineage を基準とし、複数経路の扱いは後に決める。

```mermaid
flowchart LR
  A["Origin"] --> X["操作 X"] --> B["Variant B"]
  B --> Y["操作 Y"] --> C["Variant C"]
  A --> Z["操作 Z"] --> D["Variant D"]
```

　ノード対応は異なる state のノード間に記録する。保存・更新・移動・削除・挿入・置換・分割・統合・対応不明が候補となる。削除したノードが結果の active tree に存在しなくても、元の対象・範囲・操作を辿れるようにする。既知の操作を根拠とする対応は、独立ソース間で推定した対応と区別する。推定結果からはアルゴリズム・根拠・必要に応じて確からしさを追えるようにする。

　研究用の出力には state と内容の参照、親と origin、操作値と適用イベント、対象・payload・前提条件、投影状態、診断、対応の根拠を含める。永続 ID の形式、保存先、ソースや木を埋め込むか参照するかは未決定。現行の編集 API は単発の結果を持ち、派生グラフやノード対応を生成しない。

## 実装の責務

| 場所 | 責務 |
| --- | --- |
| `crates/astars-core/src/lib.rs` | parser 固有型を出さない公開 facade。parse の入口、公開型と `AstarsError` |
| `crates/astars-core/src/syntax.rs` | 現行の arena、working source、query、splice、incremental re-parse |
| `crates/astars-core/src/parse/` と `diagnostics.rs` | parser と grammar の選択、回復ノードからの診断 |
| `bindings/python/` と `bindings/node/` | 各ランタイムへの値・エラーの変換。Python は `PyParseResult`、Node は `JsSyntaxTree` を返す。共通操作の意味論は core に委譲する |
| [旧 Python 実装](../prototype-python/README.md) | 研究・検証済みの設計を参照する frozen prototype |

　依存方向は consumer → binding → core → 内部 parser adapter とする。将来は Program State、source、operation、provenance の責務を独立して扱う。provenance graph を core に置くか複数 state を管理する上位層に置くか、CST と正規化構造をどこまで共有するか、言語 adapter の境界をどの粒度で抽象化するかは未決定である。
