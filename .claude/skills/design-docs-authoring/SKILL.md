---
name: design-docs-authoring
description: Astars の設計契約、実装境界、ADR を新規作成または更新するときの記載先と更新手順を定める。
---

# Astars の設計文書

- [文書索引](../../../docs/README.md) で記載先を確認し、表記は [document-style](../document-style/SKILL.md) に従う。
- [設計](../../../docs/DESIGN.ja.md) の該当章を更新する。プログラム状態、ソースと座標、編集操作、派生と対応関係、実装の責務の順に扱う。現行の振る舞い、採用済みで未実装の契約、未決の案を明示する。
- [戦略](../../../docs/STRATEGY.ja.md) は利用要求と各 Stage の完了条件を、[開発](../../../docs/DEVELOPMENT.ja.md) は現在地と検証結果を扱う。必要な箇所へリンクする。
- 個別の設計提案は [ADR](../../../docs/design/decisions/README.md) に1件1ファイルで置く。名前は `NNNN-short-decision-title.ja.md` とし、番号は再利用しない。索引に追加する。
- ADR は `Proposed`、`Accepted`、`Superseded` の状態を明示し、背景、選択、結果、代替案、関連資料を記録する。採用した契約は設計文書に反映する。置き換えた ADR は履歴として残し、置き換え先を示す。
