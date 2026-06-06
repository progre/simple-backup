use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sevenz_rust2::encoder_options::Lzma2Options;
use sevenz_rust2::{ArchiveEntry, ArchiveWriter, SourceReader};
use walkdir::WalkDir;

use crate::logger::Logger;

pub fn run_backup(
    backup_entries: &HashMap<String, Vec<String>>,
    output_path: &Path,
    logger: &mut Logger,
) -> Result<()> {
    let mut writer = ArchiveWriter::create(output_path)
        .with_context(|| format!("アーカイブの作成に失敗しました: {}", output_path.display()))?;

    writer.set_content_methods(vec![Lzma2Options::from_level(9).into()]);

    // 全エントリを収集してからソリッド圧縮で一括追加する
    let mut entries: Vec<ArchiveEntry> = Vec::new();
    let mut readers: Vec<SourceReader<File>> = Vec::new();

    for (key, sources) in backup_entries {
        println!("  [{}]", key);
        for source_str in sources {
            // Windows/Unix どちらの末尾区切り文字も除去して正しくパスを解析する
            let normalized = source_str.trim_end_matches(['\\', '/']);
            let source_path = PathBuf::from(normalized);

            if !source_path.exists() {
                logger.warn(&format!("パスが存在しません: {}", source_str));
                continue;
            }

            if source_path.is_dir() {
                collect_directory(&source_path, key, &mut entries, &mut readers)?;
            } else {
                collect_file(&source_path, key, &mut entries, &mut readers)?;
            }
        }
    }

    writer
        .push_archive_entries(entries, readers)
        .context("アーカイブへの追加に失敗しました")?;

    writer
        .finish()
        .context("アーカイブの書き込みに失敗しました")?;

    Ok(())
}

/// 単一ファイルをエントリリストに追加する
fn collect_file(
    path: &Path,
    key: &str,
    entries: &mut Vec<ArchiveEntry>,
    readers: &mut Vec<SourceReader<File>>,
) -> Result<()> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .with_context(|| format!("ファイル名の取得に失敗しました: {}", path.display()))?;

    let archive_name = format!("{}/{}", key, file_name);
    println!("    追加: {}", archive_name);

    entries.push(ArchiveEntry::from_path(path, archive_name));
    readers.push(
        File::open(path)
            .with_context(|| format!("ファイルを開けません: {}", path.display()))?
            .into(),
    );

    Ok(())
}

/// ディレクトリを再帰的に走査し、エントリリストに追加する
fn collect_directory(
    dir_path: &Path,
    key: &str,
    entries: &mut Vec<ArchiveEntry>,
    readers: &mut Vec<SourceReader<File>>,
) -> Result<()> {
    // dir_path の親をベースとしてstrip_prefixすることで
    // "foldername/file.ext" という相対パスが得られる
    let base = dir_path.parent().unwrap_or(Path::new(""));

    for entry in WalkDir::new(dir_path).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }

        let entry_path = entry.path();
        let relative = entry_path.strip_prefix(base).with_context(|| {
            format!(
                "パスの相対化に失敗しました: {} (base: {})",
                entry_path.display(),
                base.display()
            )
        })?;

        // Windowsバックスラッシュをスラッシュに統一
        let relative_str = relative.to_string_lossy().replace('\\', "/");
        let archive_name = format!("{}/{}", key, relative_str);
        println!("    追加: {}", archive_name);

        entries.push(ArchiveEntry::from_path(entry_path, archive_name));
        readers.push(
            File::open(entry_path)
                .with_context(|| format!("ファイルを開けません: {}", entry_path.display()))?
                .into(),
        );
    }

    Ok(())
}
