# Astars の開発

　この文書は開発プロセス、実証の現在地、直近の作業、検証結果の正本とする。利用要求と Stage の完了条件は [戦略](STRATEGY.ja.md)、不変条件と現行 API の契約は [設計](DESIGN.ja.md)、個別提案の状態と理由は [ADR](design/decisions/README.md) を参照する。配布版の範囲と公開作業は [次回リリース](release/NEXT_RELEASE.ja.md) で管理する。

## 開発の進め方

　利用シナリオから導くトップダウン要求と、構造・アルゴリズム・実装の検証から得るボトムアップ要求を、一つの検証対象に結びつける。利用者が観測できる成果と、それを支える設計上の性質の両方を確認する。現在の実装を足場にし、必要性が実例で確認できた小さな primitive を組み合わせて進める。要求が衝突したら前提、選択肢、影響を記録する。

1. ユーザーと Codex で、対象 Stage、利用シナリオ、期待する結果、守る性質を確認する。未合意の期待は仮説として記す。
2. Claude Code で現行の公開 API を使う最小の再現例を実行する。検証依頼ではライブラリの挙動を変更せず、期待、実測、差分、未確認事項を分けて記録する。デモは要求を具体化する材料として使い、実装の証拠には API を実行した結果を使う。
3. ユーザーと Codex で差分を検討し、実装変更、要求の見直し、後続 Stage への持ち越しを判断する。個別の設計判断は ADR に、有効な契約は設計文書に反映する。
4. 実装依頼と受け入れ条件が揃ったら、Claude Code がその範囲を実装する。同じ再現例で再検証し、関係するテストと文書を更新する。判断が必要な論点は実測とともにユーザーへ返す。

### モデルベース開発

　state、relation、操作、失敗、不変条件のうち、判断に影響する最小範囲を形式モデルまたは実行可能な参照モデルとして表す。まず、固定の具体例で参照モデルの期待値と実装の結果を照合する。比較の基準と観測方法が定まったら、入力や操作を生成する property-based test に広げる。状態遷移など別の性質が対象になったときは、反例探索や有限 model checking を含め、その性質に合う手法を選ぶ。

　公開 API で利用シナリオを観測した証拠と、core で内部表現や不変条件を照合した証拠を分けて記録する。両方を対象の要求と契約に対応づけ、Stage の判定に使う。証明、有限範囲の反例不在、テストで確認した事例は、それぞれの適用範囲を記録する。公開契約を変更する場合はモデルと検証例も見直す。

## 現在地と作業順

　現在は **Stage 2 の実証と堅牢化**。Stage 1 の基本機能は実装済み。Stage 2 の置換・削除と診断取得の土台はあるが、reference workflow の実ランタイム検証と、不正 ID・offset、深い木、FFI 境界の検証が残る。個々の実装範囲と制約は [設計](DESIGN.ja.md) を参照する。

1. [Stage 2 の削除2ケース](#stage-2-構造を指定した削除) を公開 API で観測し、Rust core の全バイト列を参照モデルと照合する。
2. 実測を踏まえて reference workflow の自動テストと、ID・offset・深い木・FFI 境界の検証を進める。
3. 次回配布の範囲と版は [リリース計画の未決事項](release/NEXT_RELEASE.ja.md#open-decisions) で確認する。
4. Stage 2 で得た証拠を基に、Stage 3 の操作値、入力の識別、再生条件を検討する。最小操作集合の提案と状態は [ADR 0005](design/decisions/0005-stage-3-minimum-operation-set.ja.md) を参照する。

## Stage 別の検証記録

　ここには Stage ごとのシナリオ、参照する契約、観測方法、実測と判断を残す。次の Stage に進むときはこの節に項目を追加し、直近の作業順を更新する。再利用する検証手順は [モデルベース開発](#モデルベース開発)、操作の意味は [設計](DESIGN.ja.md) に置く。

### Stage 2 構造を指定した削除

　入力は次の UTF-8 Python ソースとし、末尾に改行を含める。両ケースとも同じ未編集の入力を起点とする。Python binding の公開 API を優先し、kind・親子関係・field から対象を解決する。

```python
def process(x):
    value = x + 1
    print(value)
    return value
```

**具体例と期待**

| ケース | 利用者が観測したい結果 |
| --- | --- |
| 文全体の削除 | `print(value)` を含む文を空文字列に置換する。代入と `return value` は残り、構文エラーが報告されない |
| 右辺のみの削除 | `x + 1` を空文字列に置換する。不完全な代入と後続2文のソースが残り、結果の木と診断を取得できる。回復木での後続文の表現は実測する |

　利用者の到達条件は [戦略](STRATEGY.ja.md#stage-2--structure-addressed-source-edit)、元の状態と対象外の bytes は [ソース削除の契約](DESIGN.ja.md#ソース削除の契約) を参照する。改行、空白、コメントがどの範囲に含まれるかを記録し、行全体を削除する仕様が必要かは実測後に判断する。

**公開 API での観測**

1. 文のケースは `print(value)` を含む式文そのもの、右辺のケースは代入の `right` field の `x + 1` を選ぶ。操作前に kind・親子関係・field・source slice で意図と一致することを確かめ、API と byte span を記録する。
2. `replace(target, "")` を呼び、結果型と公開 API から取得できたソースを `repr` 等で記録する。取得した slice の範囲も添える。root の slice から全 working bytes の一致までは判定できない。
3. 編集前の木を再度 query し、元の対象とソースが引き続き観測できることを確認する。編集後は木の取得と診断の有無を確認し、診断の件数・種類・範囲、回復木での後続文の表現は実測として残す。

**Rust core でのバイト列照合**

1. 同じ入力で2ケースの具体例テストを用意する。対象を構造から解決し、入力 bytes と対象 span を独立した参照関数に渡す。参照関数は [削除の式](DESIGN.ja.md#ソース削除の契約) から期待値を計算する。
2. core 内部のテストで結果の全 working bytes を参照値と照合する。編集前に採取した元の bytes と構造の観測値も、適用後の入力木と比較する。照合には内部の bytes を使い、公開 API は追加しない。
3. 具体例でこの照合が成立したら、同じ参照関数を property-based test に使う。構造から解決できる有効な対象を持つ入力を生成し、対象の前後に UTF-8 の多バイト文字、CRLF、空白やコメントがある場合へ広げる。各入力で結果の全 bytes と入力状態の保持を確認する。不正な ID や offset は、対象の検証に関する別のテストで扱う。

**実測と判定**

　対象 commit: `da4b34a`。実行環境: macOS (Darwin 27.2.0)、Rust 1.92.0、Python 3.14.6（`bindings/python/.venv`、`maturin develop --release` で再ビルド）。再現コードは [examples/python/stage2_delete_verification.py](../examples/python/stage2_delete_verification.py)、core 側の固定2ケーステストは `crates/astars-core/src/syntax.rs` の `stage2_delete_whole_statement_matches_independent_reference_bytes` / `stage2_delete_assignment_right_field_matches_independent_reference_bytes` に置く。実行コマンドは `cargo test -p astars-core --lib stage2`、`python3 examples/python/stage2_delete_verification.py`。

　文全体の削除は、期待・公開 API の実測・core の実測が一致した。`print(value)` を含む `expression_statement`（byte span `(38, 50)`）を `replace(target, "")` した結果は `def process(x):\n    value = x + 1\n    \n    return value\n` で、`delete_bytes(B, 38, 50)` の参照値と一致する。診断は 0 件、`assignment` と `return_statement` はソースを保ったまま残り、`call` は消えた。編集前の木から対象 node のソースも引き続き観測できる。

　右辺のみの削除は、working bytes の一致という期待は成立したが、構文的な結果は期待と異なった。代入の `right` field（`x + 1`、byte span `(28, 33)`）を `replace(target, "")` した結果は `def process(x):\n    value = \n    print(value)\n    return value\n` で、`delete_bytes(B, 28, 33)` の参照値と一致する。一方、診断は 0 件のままで、`print(value)` 文は独立した文としては残らず、tree-sitter-python の grammar が `value = ` 直後の改行を区切りとして扱わずに同じ `assignment` の `right` field（`call` kind）へ取り込んだ。この bytes 列を `parse_str` で独立に新規 parse しても同じ構造になるため、incremental re-parse 特有の現象ではなく grammar 自体の振る舞いである。実際、同じ bytes 列を CPython の `compile()` に渡すと `SyntaxError: invalid syntax` になる。したがって tree-sitter-python の診断（`has_error()` 由来）は、CPython が受理する構文かどうかの判定には使えない場合がある。

　未確認・判断待ち: (1) この grammar 上の merge は `value = ` と次行の式が同じ indent で続く場合に一般的に起きるのか、他の演算子・複数行にわたる場合も同様かは未検証。(2) 診断が実質的に不完全な構文を見逃す今回のケースが、Stage 2 の「結果が構文不完全でも診断を観測できる」契約（[ソース削除の契約](DESIGN.ja.md#ソース削除の契約)）にとって許容できる gap か、診断側の対応が必要かはユーザー判断待ち。(3) 行全体を削除する専用仕様が必要かは、Case A で意図しない空行が残る以外の問題が実測されていないため、現時点では不要と判断する余地がある。
