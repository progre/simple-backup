use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

/// 警告を標準エラーとログファイルの両方に出力するロガー。
/// ログファイルは最初の警告が発生した時点で作成される。
pub struct Logger {
    log_path: PathBuf,
    file: Option<File>,
}

impl Logger {
    pub fn new(log_path: PathBuf) -> Self {
        Self {
            log_path,
            file: None,
        }
    }

    pub fn warn(&mut self, msg: &str) {
        eprintln!("  警告: {}", msg);

        // 初回警告時にログファイルを作成する
        if self.file.is_none() {
            match File::create(&self.log_path) {
                Ok(f) => self.file = Some(f),
                Err(e) => eprintln!(
                    "  ログファイルの作成に失敗しました: {}: {}",
                    self.log_path.display(),
                    e
                ),
            }
        }

        if let Some(file) = &mut self.file {
            let _ = writeln!(file, "警告: {}", msg);
        }
    }
}
