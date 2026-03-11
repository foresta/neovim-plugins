# hello.nvim

Neovim プラグインの基本構造を学ぶためのサンプルプラグイン。Rust (nvim-oxi) で実装。

## ビルド

Rust ツールチェインが必要です。

```sh
cd hello.nvim
make build
```

これにより `lua/hello_rust.so` が生成されます。

## インストール

### lazy.nvim

```lua
{
  dir = "~/work/personal/neovim-plugins/hello.nvim",
  build = "make build",
}
```

### 手動

```vim
:set runtimepath+=~/work/personal/neovim-plugins/hello.nvim
:runtime plugin/hello.lua
```

> **Note:** `runtimepath` の追加だけでは `plugin/` 内のファイルは自動で読み込まれません。
> `runtime` コマンドで明示的にソースするか、Neovim を再起動してください。

## 使い方

```lua
-- デフォルト（"Hello, World!"）
require("hello").setup()

-- カスタム名
require("hello").setup({ name = "Kaz" })
```

`:Hello` コマンドで挨拶メッセージが表示されます。

## ファイル構成

```
hello.nvim/
├── Cargo.toml                # Rust プロジェクト設定
├── Makefile                  # ビルド自動化
├── src/
│   └── lib.rs                # Rust 実装本体
├── lua/
│   ├── hello/
│   │   └── init.lua          # Lua shim（Rust モジュールに委譲）
│   └── hello_rust.so         # ビルド成果物（.gitignore 推奨）
├── plugin/
│   └── hello.lua             # :Hello コマンド登録
└── README.md
```
