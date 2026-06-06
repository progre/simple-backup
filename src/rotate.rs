use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};

use crate::config::RotateConfig;

pub fn rotate(output_path: &Path, config: &RotateConfig) -> Result<()> {
    // output_path が既存のディレクトリを指している場合は即エラー
    if output_path.is_dir() {
        anyhow::bail!(
            "出力先にディレクトリが指定されています。ファイルパスを指定してください: {}",
            output_path.display()
        );
    }

    let dir = output_path.parent().unwrap_or(Path::new("."));

    std::fs::create_dir_all(dir)
        .with_context(|| format!("出力ディレクトリの作成に失敗しました: {}", dir.display()))?;

    let stem = output_path
        .file_stem()
        .and_then(|s| s.to_str())
        .context("出力パスのファイル名が不正です")?;
    let ext = output_path
        .extension()
        .and_then(|e| e.to_str())
        .context("出力パスに拡張子がありません")?;

    // 既存のローテートファイルを収集: (インデックス, パス)
    let mut rotated: Vec<(u32, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("ディレクトリの読み込みに失敗しました: {}", dir.display()))?
    {
        let entry = entry?;
        // ディレクトリはスキャン対象から除外する
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if let Some(idx) = parse_rotation_index(&name, stem, ext) {
            rotated.push((idx, entry.path()));
        }
    }

    // 高インデックス順に処理（上書き防止のため降順）
    rotated.sort_by_key(|a| std::cmp::Reverse(a.0));

    for (old_idx, path) in &rotated {
        let new_idx = old_idx + 1;
        let mtime = get_mtime(path)?;
        if should_delete(new_idx, mtime, config) {
            std::fs::remove_file(path)
                .with_context(|| format!("ファイルの削除に失敗しました: {}", path.display()))?;
            println!("  削除: {}", path.display());
        } else {
            let new_name = format!("{}.{}.{}", stem, new_idx, ext);
            let new_path = dir.join(&new_name);
            std::fs::rename(path, &new_path).with_context(|| {
                format!(
                    "ファイルのリネームに失敗しました: {} → {}",
                    path.display(),
                    new_path.display()
                )
            })?;
            println!(
                "  リネーム: {} → {}",
                path.file_name().unwrap().to_string_lossy(),
                new_name
            );
        }
    }

    // ベースファイルを .1 にリネーム（通常ファイルの場合のみ）
    if output_path.is_file() {
        let rotated_1_name = format!("{}.1.{}", stem, ext);
        let rotated_1_path = dir.join(&rotated_1_name);
        std::fs::rename(output_path, &rotated_1_path).with_context(|| {
            format!(
                "ファイルのリネームに失敗しました: {} → {}",
                output_path.display(),
                rotated_1_path.display()
            )
        })?;
        println!(
            "  リネーム: {} → {}",
            output_path.file_name().unwrap().to_string_lossy(),
            rotated_1_name
        );
    }

    Ok(())
}

/// ファイル名からローテートインデックスを解析する
/// 対象フォーマット: `{stem}.{N}.{ext}` (N は正の整数)
fn parse_rotation_index(name: &str, stem: &str, ext: &str) -> Option<u32> {
    let prefix = format!("{}.", stem);
    let suffix = format!(".{}", ext);
    let total_fixed = prefix.len() + suffix.len();
    // name.len() > total_fixed を先に確認してスライス範囲の正当性を保証する
    if name.len() > total_fixed && name.starts_with(&prefix) && name.ends_with(&suffix) {
        let middle = &name[prefix.len()..name.len() - suffix.len()];
        if middle.chars().all(|c| c.is_ascii_digit()) {
            middle.parse::<u32>().ok().filter(|&n| n > 0)
        } else {
            None
        }
    } else {
        None
    }
}

fn get_mtime(path: &Path) -> Result<SystemTime> {
    let metadata = std::fs::metadata(path)
        .with_context(|| format!("メタデータの取得に失敗しました: {}", path.display()))?;
    metadata.modified().context("更新日時の取得に失敗しました")
}

fn should_delete(new_idx: u32, mtime: SystemTime, config: &RotateConfig) -> bool {
    if new_idx <= config.minrotate {
        return false;
    }
    let mtime_dt: DateTime<Utc> = mtime.into();
    let age_days = Utc::now().signed_duration_since(mtime_dt).num_days();
    age_days > config.maxage as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rotation_index() {
        assert_eq!(
            parse_rotation_index("thbackup.1.7z", "thbackup", "7z"),
            Some(1)
        );
        assert_eq!(
            parse_rotation_index("thbackup.10.7z", "thbackup", "7z"),
            Some(10)
        );
        assert_eq!(parse_rotation_index("thbackup.7z", "thbackup", "7z"), None);
        assert_eq!(
            parse_rotation_index("thbackup.0.7z", "thbackup", "7z"),
            None
        );
        assert_eq!(parse_rotation_index("other.1.7z", "thbackup", "7z"), None);
        assert_eq!(
            parse_rotation_index("thbackup.1.tar.gz", "thbackup", "7z"),
            None
        );
    }
}
