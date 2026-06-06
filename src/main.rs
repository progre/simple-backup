mod backup;
mod config;
mod logger;
mod rotate;

use std::path::Path;

use anyhow::Result;

fn main() {
    if let Err(e) = run() {
        eprintln!("エラー: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let config_path = Path::new("simple-backup.toml");

    // Step 1: 設定読み込み
    println!("[1/3] 設定ファイルを読み込み中...");
    let (config, output_path) = config::load_config(config_path)?;
    println!("  出力先: {}", output_path.display());
    println!(
        "  ローテート: maxage={}日, minrotate={}個",
        config.rotate.maxage, config.rotate.minrotate
    );
    println!("  バックアップ対象: {}グループ", config.backup.len());

    // Step 2: ログローテート
    println!("[2/3] ログローテートを実行中...");
    let log_path = output_path.with_extension("log");
    rotate::rotate(&output_path, &config.rotate)?;
    rotate::rotate(&log_path, &config.rotate)?;
    println!("  完了");

    // Step 3: 収集と圧縮
    println!("[3/3] ファイルを収集・圧縮中...");
    let mut logger = logger::Logger::new(log_path);
    backup::run_backup(&config.backup, &output_path, &mut logger)?;
    println!("完了: {}", output_path.display());

    Ok(())
}
