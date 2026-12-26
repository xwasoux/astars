# リリースとタグ

1. `develop` 上でリリース対象、バージョン及び必要な検証を確定する。対象を確定した後に新しい開発変更が加わった場合は対象範囲と検証を見直す。
2. リリース条件を満たした `develop` を、承認後に `main` へマージする。統合条件とマージ方式は [マージ](merges.md) に従う。
3. `main` 上の公開対象コミットで必要な検証を確認する。そのコミットに、承認後に `vMAJOR.MINOR.PATCH` 形式の annotated tag を作成する。
4. タグの対象、バージョン情報及び公開する成果物のソースが一致することを確認する。
5. 承認されたタグの push と成果物の公開をそれぞれ実施し、公開結果を確認する。

　タグの移動及び公開済みタグの上書きは行わない。バージョニングや公開の具体的な条件・失敗時の対処は、対象リポジトリのリリース規約に従う。

```mermaid
sequenceDiagram
  participant Develop as develop
  participant Main as main
  participant Remote as リモート
  participant Publish as 公開先

  Develop->>Develop: 対象・バージョン・必要な検証を確定
  Develop->>Main: リリース条件を満たし、承認後にマージ
  Main->>Main: 公開対象コミットを検証
  Main->>Main: 承認後に対象コミットへ annotated tag を付与
  Note over Main,Publish: タグ・バージョン・成果物のソースを照合
  Main->>Remote: 承認後にタグを push
  Main->>Publish: 承認後に成果物を公開
  Note right of Publish: 公開結果を確認
```
