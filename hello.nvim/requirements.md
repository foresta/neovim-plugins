# hello.nvim - Neovim Plugin 学習用サンプル

## 目的

Neovim プラグインの基本的な仕組み（ディレクトリ構造、モジュール、setup パターン、コマンド登録）を学ぶための最小限のプラグイン。Rust (nvim-oxi) でコアロジックを実装し、Lua shim で Neovim に公開する構成。

## 機能要件

### 1. 挨拶メッセージの表示

- ユーザーコマンド `:Hello` を実行すると、挨拶メッセージを表示する
- デフォルトメッセージ: `Hello, World!`
- `setup()` で `name` オプションを渡すと、メッセージをカスタマイズできる
  - 例: `require("hello").setup({ name = "Kaz" })` → `Hello, Kaz!`

## 非機能要件

- 言語: Rust (nvim-oxi) + Lua shim
- 対応バージョン: Neovim 0.9.0 以上
- 外部依存: `nvim-oxi` クレート (v0.5)
- ビルドツール: Cargo, Make

## ディレクトリ構造

```
hello.nvim/
├── .cargo/
│   └── config.toml       -- macOS 向けリンカ設定
├── Cargo.toml             -- Rust プロジェクト設定
├── Makefile               -- ビルド自動化
├── src/
│   ├── lib.rs             -- nvim-oxi プラグインエントリポイント
│   ├── core.rs            -- 純粋なビジネスロジック（greet_message）
│   └── bridge.rs          -- Neovim API とのブリッジ（setup/greet）
├── lua/
│   ├── hello/
│   │   └── init.lua       -- Lua shim（Rust モジュールに委譲）
│   └── hello_rust.so      -- ビルド成果物（.gitignore 推奨）
├── plugin/
│   └── hello.lua          -- コマンド登録（:Hello）
└── README.md
```

## 学べること

| 概念 | 対応箇所 |
|------|----------|
| nvim-oxi によるプラグイン定義 | `src/lib.rs` の `#[oxi::plugin]` マクロ |
| Rust-Lua ブリッジパターン | `src/bridge.rs` の Dictionary 操作 |
| ビジネスロジックの分離とテスト | `src/core.rs` の純粋関数 + `#[cfg(test)]` |
| グローバル状態管理 (`Mutex`) | `src/bridge.rs` の `static OPTS` |
| Lua shim パターン | `lua/hello/init.lua` での Rust モジュール委譲 |
| `setup()` パターンとオプション処理 | `bridge::setup()` + `parse_opts()` |
| ユーザーコマンドの登録 | `plugin/hello.lua` の `nvim_create_user_command` |
| メッセージ表示 | `api::notify()` (nvim-oxi 経由) |
| `plugin/` と `lua/` の役割の違い | ディレクトリ構造全体 |
| macOS 向けダイナミックリンク設定 | `.cargo/config.toml` |
