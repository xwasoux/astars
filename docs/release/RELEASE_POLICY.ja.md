# Astars Release Policy

ステータス: Active

関連文書:

- [RELEASE_PROCESS.ja.md](RELEASE_PROCESS.ja.md)
- [NEXT_RELEASE.ja.md](NEXT_RELEASE.ja.md)
- [../strategy/ROADMAP.ja.md](../strategy/ROADMAP.ja.md)
- [../../CHANGELOG.md](../../CHANGELOG.md)

## この文書について

　この文書は、Astarsのrelease unit、versioning、compatibility、tag、branchに関する長期的な規約を定義する。具体的なrelease 手順は`RELEASE_PROCESS`、次回だけのscopeとgateは`NEXT_RELEASE`が扱う。

　現在のversionや作業進捗、完了済みreleaseの詳細は本書へ記載しない。

## Release Unit

　AstarsはRust coreとPython / Node bindingを一つのrelease unitとして扱う。

| Component | Distribution | Public name | Publication |
|---|---|---|---|
| Rust core | Cargo workspace | `astars-core` | crates.io 公開は未決定 |
| Python binding | PyPI | `astars-py` / module `_astars` | publishする |
| Node binding | npm | `@astars/native` | publishする |

　3 componentは同じversion 番号へ揃える。bindingごとの独立 versioningは、release cadenceを分ける具体的な必要が生じるまで導入しない。

## Versioning Policy

　`MAJOR.MINOR.PATCH`形式を使用する。

- `v0.x`のminor releaseは、機能追加と必要なbreaking changeを含み得る
- patch releaseは、同じminor lineに対する互換性を意図したbug fixとrelease 修正に使用する
- publish 済みversionは再利用しない
- Python、Node、Cargo metadataのversionはrelease 前に一致させる
- `v1.0.0`はpublic API stabilityを宣言できる条件が定まるまで設定しない

　旧 Python-only implementationの`v0.1.0`とRust core 以降は実装系統が異なるが、repositoryのversion sequenceは継続する。

## Compatibility Policy

　`v0.x`ではAPI 変更を許容する。ただし、breaking changeを無通知で混入させない。

　releaseごとに次を明示する。

- public APIの追加・変更・削除
- source / serialized data compatibilityへの影響
- Python / Node binding 間のsemantic parity
- migrationが必要な場合の手順

　bindingの外形はruntime 制約により異なってよいが、同じcore operationの意味論は一致させる。

## Branch Policy / Tag Policy

　branch・merge・tagの規約は `git-workflow` skill（`.claude/skills/git-workflow/`）が定める。release tagのversion metadataは、PyPI / npm / Cargo metadataのversionと一致させる。

## Publication Invariants

　releaseは次を満たさなければならない。

1. `NEXT_RELEASE`のscopeがfreezeされている
2. required verificationがclean checkoutで成功している
3. version metadataが一致している
4. changelogが対象 versionについて確定している
5. tag 対象 commitが`main`に存在する
6. Python / Node artifactが同じcore semanticsを公開する
7. publish 後にregistryからinstallしてsmoke testできる

　一方のregistryだけpublishされたpartial releaseを、同一 versionの再利用で修復しない。artifactを変更せず再実行できない場合は、原因を修正して新しいpatch versionを発行する。

## Release Record

　公開済みreleaseの事実は次を正とする。

- Git tag
- registry 上のartifact
- `CHANGELOG.md`
- GitHub Releaseを使用する場合はそのrelease note

　`CHANGELOG.md`のversion 見出しにはtag dateを記録する。registryへの公開が同日でない場合は、各 registryのpublish 完了日をrelease recordへ併記し、tag dateと「利用可能になった日」を混同しない。

　完了済みreleaseの作業記録を`NEXT_RELEASE`へ残し続けない。

## Open Decisions

- `astars-core`をcrates.ioへpublishするか
- `v1.0.0`のstability gate
- bindingをlockstep versioningから分離する条件
- release signing / provenance attestationを導入する時期
