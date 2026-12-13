# Astars Design Documents

ステータス: 再構成中

　このディレクトリは、Astars の戦略を実現するための target design、不変条件、設計判断を管理する。

　Astars の目的・利用者・優先順位は [../strategy/STRATEGY.ja.md](../strategy/STRATEGY.ja.md)、実装と実証の段階は [../strategy/ROADMAP.ja.md](../strategy/ROADMAP.ja.md)、具体的な workflow は [../strategy/USE_CASES.ja.md](../strategy/USE_CASES.ja.md) を参照する。

　新しい内容をどこへ書くか、どの節構成にするかは `design-docs-authoring` skill（`.claude/skills/design-docs-authoring/`）を参照する。

## 読む順序

　設計全体を理解する場合は、次の順序で読む。

1. [PROGRAM_MODEL.ja.md](PROGRAM_MODEL.ja.md)
2. [SOURCE_MODEL.ja.md](SOURCE_MODEL.ja.md)
3. [OPERATION_MODEL.ja.md](OPERATION_MODEL.ja.md)
4. [PROVENANCE_MODEL.ja.md](PROVENANCE_MODEL.ja.md)
5. [ARCHITECTURE.ja.md](ARCHITECTURE.ja.md)
6. 必要な [decisions/](decisions/) の ADR

## 文書一覧

### `PROGRAM_MODEL.ja.md`

Astars が program をどのような state / structure として扱うかを定義する中心文書。

主な対象:

- Program State
- syntax structure / normalized structure / edit graph の関係
- node / edge / parent / child / field
- valid state / incomplete state
- parser recovery と編集由来の欠落情報の違い
- node identity の有効範囲
- placeholder / tombstone / operation overlay の設計候補
- model が満たす不変条件

### `SOURCE_MODEL.ja.md`

source representation と program structure の対応を定義する。

主な対象:

- source bytes / decoded text / encoding
- byte span / point / line / column
- newline / invalid UTF-8
- node と source slice の mapping
- comment / whitespace / trivia
- diagnostics の source location
- source projection / regeneration
- formatting preservation の保証範囲

### `OPERATION_MODEL.ja.md`

program structure に対する operation の意味論と適用規約を定義する。

主な対象:

- structural target / address
- Insert / Delete / Replace / Move / Graft 等の operation 候補
- operation validation
- operation application pipeline
- before / after Program State
- operation result
- replay / composition / serialization の要求
- structure-addressed text edit と graph-native edit の違い

### `PROVENANCE_MODEL.ja.md`

program state、operation、node の派生関係を定義する。

主な対象:

- state / operation identity
- origin / parent / child variant
- sequential edit / independent variant
- node correspondence
- deleted / replaced node の provenance
- operation sequence
- lineage graph
- 既知の operation による lineage と、独立した二木の structural matching の違い

### `ARCHITECTURE.ja.md`

各 design model を実装上の layer、crate、module、binding へ配置する。

主な対象:

- system boundary
- target architecture
- current implementation
- target と current の gap
- dependency direction
- module responsibility
- public / internal boundary
- Rust core と Python / Node binding の関係

　個別 operation の意味論、座標系の選択理由、研究 scenario はこの文書へ集約しない。

### `decisions/`

　Architecture Decision Record(ADR)を置く。ファイル名・節構成は `design-docs-authoring` skill が定める形式に従う。model 文書には現在有効な規約を書き、なぜその規約を選んだか、どの案を退けたかは ADR に残す。

## 将来必要になった時点で追加する文書

　現時点では作成しない。

- `LANGUAGE_ADAPTER_CONTRACT.ja.md`: second language 導入時
- `PUBLIC_API_MODEL.ja.md`: Program State / Operation を stable API として公開する段階
- `STORAGE_MODEL.ja.md`: lineage graph / dataset の永続形式が必要になった段階

　文書名を先に予約するためだけに空の design document を増やさない。
