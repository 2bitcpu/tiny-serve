# tiny-serve

静的ファイルを配信する小さなHTTPサーバーです。

## 使い方

```sh
docker build -f dockerfile -t tiny-serve .
docker run --rm -p 3000:3000 tiny-serve
```

`http://localhost:3000` で `html` ディレクトリを配信します。

## オプション

| 短縮 | ロング | 説明 | デフォルト |
|---|---|---|---|
| `-h` | `--host` | ホスト | `0.0.0.0` |
| `-p` | `--port` | ポート | `3000` |
| `-d` | `--publish` | 配信するディレクトリ | `html` |
| `-C` | `--no-compression` | gzip圧縮を無効化 | 無効化しない |

別のディレクトリを配信する場合はマウントします。

```sh
docker run --rm -p 3000:3000 -v "$(pwd)/dist:/dist" tiny-serve --publish /dist
```

## 動作確認環境

Apple Silicon の macOS + Colima で動作確認しています。

それ以外の環境での動作は確認していません。

