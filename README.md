# simple-backup

指定したファイル・フォルダーを 7z アーカイブにバックアップする CLI ツール。

## 使い方

`simple-backup.toml` を作成したディレクトリで実行します。

```
simple-backup.exe
```

## 設定ファイル (`simple-backup.toml`)

```toml
[general]
# アーカイブの出力先（相対パスは設定ファイルからの相対）
output = 'out/backup.7z'

[rotate]
# 最大保持期間（日）。この日数を超えかつ minrotate 個を超えた世代は削除される
maxage = 365
# 最低保持個数。期間超過でもこの個数に達するまでは削除されない
minrotate = 5

[backup]
# キー   = アーカイブ内の保存先フォルダー名
# 値配列 = バックアップするファイルまたはフォルダーのパス
#
# フォルダーを指定した場合: アーカイブ内に "キー/フォルダー名/..." として格納
# ファイルを指定した場合:   アーカイブ内に "キー/ファイル名"   として格納
th05 = [
    'D:\Games\東方紅魔郷\replay\',
    'D:\Games\東方紅魔郷\score.dat',
]
documents = [
    'C:\Users\User\Documents\notes\',
]
```

## ローテート

実行するたびに既存のアーカイブを世代管理します。logrotate と同様の動作です。

```
backup.7z          ← 今回作成
backup.1.7z        ← 前回
backup.2.7z        ← 前々回
...
```

`maxage` 日を超えており、かつ `minrotate` 個を超えている世代は削除されます。

ログファイル（`backup.log`）が存在する場合も同時にローテートされます。

## ログファイル

バックアップ対象のパスが見つからないなどの警告が発生した場合、アーカイブと同じ場所に `.log` ファイルを作成して記録します。警告がなければログファイルは作成されません。

```
backup.log         ← 今回の警告
backup.1.log       ← 前回の警告
```

## ビルド

```
cargo build --release
```
