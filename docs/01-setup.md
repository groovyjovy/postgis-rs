# 環境構築 (Rust + pgrx + PostgreSQL)

PostGISっぽい自作拡張機能を Rust で書くための開発環境を整える。
pgrx は `~/.pgrx/` 配下に独自の PostgreSQL を建てる方式なので、ホストにある Homebrew の PostgreSQL とは干渉しない。

## 確認済み環境

- macOS 26.3.1 (Apple Silicon / aarch64)
- Rust 1.94.1 (rustup 経由)
- Homebrew 5.x
- Xcode Command Line Tools
- pgrx 0.18.0 / PostgreSQL 17.10

## 1. 前提のインストール状況を確認

以下が無ければ先に入れる。

```sh
xcode-select -p              # /Library/Developer/CommandLineTools が出れば OK
which brew                    # Homebrew
which cargo rustc rustup      # Rust 一式
```

## 2. Homebrew で必要なライブラリを入れる

pgrx は PostgreSQL を**ソースからビルド**するので、ICU が要る。

```sh
brew install pkgconf icu4c
```

`pkgconf` は `pkg-config` の互換実装。`icu4c` は最新が `icu4c@78` として入る。

### ICU とは

**ICU (International Components for Unicode)** は Unicode 関連処理
(文字列の照合順序、大文字/小文字変換、正規化、ロケール依存の比較) を担うライブラリ。

PostgreSQL は**コレーション (文字列のソート順)** に ICU を使う。OS 標準の `libc`
ロケールに頼ると macOS と Linux で挙動が違ったり、OS アップグレードで照合順が
変わってインデックスが壊れるリスクがある。これを避けるため PostgreSQL 16 以降は
`configure` 時に ICU を要求する (`--without-icu` で無効化は可能だが推奨しない)。

### keg-only とは

Homebrew の用語。通常パッケージは `/opt/homebrew/bin` などにシムが張られて自動で
PATH から見えるようになるが、**keg-only** に指定されたものは自動リンクされない。
理由はシステム側に同名の古いライブラリが既にあり (macOS は古い ICU を同梱している)、
バージョン違いで衝突するとアプリが落ちるため。

そのため `icu4c` は「インストールはされるが pkg-config からは見えない」状態になる。
PostgreSQL の `configure` に発見させるには `PKG_CONFIG_PATH` を手動で通す必要がある:

```sh
export PKG_CONFIG_PATH="/opt/homebrew/opt/icu4c@78/lib/pkgconfig:$PKG_CONFIG_PATH"
```

これは次のステップで実際に使う。

## 3. cargo-pgrx のインストール

```sh
cargo install --locked cargo-pgrx
cargo pgrx --version          # cargo-pgrx 0.18.0 など
```

数分かかる (rustls, zstd-sys あたりのビルドが重い)。

## 4. PostgreSQL を pgrx 配下に展開

全バージョン (pg13〜pg18) を入れると 2〜3 時間かかる。
学習目的なら **pg17 単体**で十分。後から `--pgXX` で追加可。

```sh
export PKG_CONFIG_PATH="/opt/homebrew/opt/icu4c@78/lib/pkgconfig:$PKG_CONFIG_PATH"
cargo pgrx init --pg17 download
```

完了すると下記が生える:

- `~/.pgrx/17.10/pgrx-install/`  — Postgres 17 のインストール先 (port 28817)
- `~/.pgrx/data-17/`             — データディレクトリ
- `~/.pgrx/config.toml`          — pgrx が認識する pg_config パス

## 5. 拡張機能プロジェクトの雛形を作る

リポジトリのルート (`rdb/`) で:

```sh
cargo pgrx new mygis
cd mygis
```

下記が生成される:

```
mygis/
├── Cargo.toml          # pgrx 依存、pg13〜pg18 を feature で切替
├── mygis.control       # PostgreSQL 拡張のメタデータ
├── sql/                # 追加 SQL を置く場所
├── src/lib.rs          # 拡張本体 (hello_mygis サンプル付き)
└── tests/
```

`Cargo.toml` の `default = ["pg13"]` は古いままなので、`cargo build` 単体を
叩く可能性があるなら `default = ["pg17"]` に書き換えておくと安全。
`cargo pgrx test pg17` 等で feature を明示する場合は気にしなくて良い。

## 6. 動作確認

`cargo pgrx test pg17` 一発で「ビルド → 拡張インストール → DB 起動 → テスト」が走る。
初回は依存ビルドで 1〜2 分。

```sh
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
cargo pgrx test pg17
```

成功ログ:

```
test tests::pg_test_hello_mygis ... ok
test result: ok. 1 passed; 0 failed
```

対話で psql を触りたいときは:

```sh
cargo pgrx run pg17
# psql 内で
mygis=# CREATE EXTENSION mygis;
mygis=# SELECT hello_mygis();
```

## トラブルシューティング

### `configure: error: ICU library not found`

`PKG_CONFIG_PATH` が icu4c を含んでいない。
セッションで都度設定するか、`~/.zshrc` 等に永続化:

```sh
export PKG_CONFIG_PATH="/opt/homebrew/opt/icu4c@78/lib/pkgconfig:$PKG_CONFIG_PATH"
```

失敗後は `~/.pgrx/17.10` と `~/.pgrx/17.10_unpack` を消してから再走する。

```sh
rm -rf ~/.pgrx/17.10 ~/.pgrx/17.10_unpack
```

### `Failed to run rustfmt, is it installed?`

pgrx の bindgen が生成バインディングを整形するのに `rustfmt` を要求する。
`rustup component add rustfmt` で本体は入るが、`~/.cargo/bin/` に proxy shim が
無い構成だと PATH から見えない (`which rustfmt` が空)。対処:

```sh
# 一時的: PATH を通す
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"

# 永続化: シンボリックリンクを張る
ln -s ~/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustfmt ~/.cargo/bin/rustfmt
```

### `cargo pgrx run pg17` がインタラクティブで止まる

`cargo pgrx run` は psql を開く前提のコマンド。非対話で SQL を流したいなら
`cargo pgrx test` を使うか、`cargo pgrx install` で拡張だけ入れて
`cargo pgrx start pg17` + 外部 psql で接続する。

## 開発ループの基本コマンド

| コマンド                          | 用途                                          |
|-----------------------------------|-----------------------------------------------|
| `cargo pgrx test pg17`            | テスト実行 (通常の開発フィードバック)         |
| `cargo pgrx run pg17`             | psql を起動して対話実行                       |
| `cargo pgrx install`              | 拡張だけインストール (DB は別途 start)        |
| `cargo pgrx start pg17` / `stop`  | pgrx 管理の Postgres サーバを起動/停止        |
| `cargo pgrx status pg17`          | サーバ稼働状況                                |
| `cargo pgrx init --pgXX download` | 別バージョンの Postgres を追加                |

## 参考

- pgrx 本体: https://github.com/pgcentralfoundation/pgrx
- pgrx 公式サンプル: https://github.com/pgcentralfoundation/pgrx/tree/master/pgrx-examples
- PostgreSQL 拡張ドキュメント: https://www.postgresql.org/docs/current/extend.html
