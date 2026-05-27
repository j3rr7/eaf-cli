use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use eaf_core::{CompressionLevel, ProgressEvent, archiver::Archiver, traversal::scan_path};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use log::info;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Parser)]
#[command(name = "eaf")]
#[command(about = "EAF CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    #[command(alias = "p")]
    Pack {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long, default_value = "normal")]
        press: CliCompressionLevel,
    },
    #[command(alias = "l")]
    List {
        #[arg(short, long)]
        input: PathBuf,
    },
    #[command(alias = "u")]
    Unpack {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(short, long)]
        file: Option<i64>,
    },
}

#[derive(ValueEnum, Clone, Debug)]
enum CliCompressionLevel {
    Fast,
    Normal,
    Hard,
}

impl From<CliCompressionLevel> for CompressionLevel {
    fn from(level: CliCompressionLevel) -> Self {
        match level {
            CliCompressionLevel::Fast => CompressionLevel::Fast,
            CliCompressionLevel::Normal => CompressionLevel::Normal,
            CliCompressionLevel::Hard => CompressionLevel::Hard,
        }
    }
}
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * 1024 * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn setup_progress_callback<'a>(archiver: Archiver, total_files: u64, verbose: bool) -> Archiver {
    if verbose || total_files == 0 {
        return archiver;
    }

    let mp = MultiProgress::new();

    let global_style = ProgressStyle::default_bar()
        .template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files ({eta})",
        )
        .unwrap()
        .progress_chars("#>-");

    let file_style = ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.green/yellow}] {bytes}/{total_bytes} {msg}")
        .unwrap()
        .progress_chars("#>-");

    let global_bar = mp.add(ProgressBar::new(total_files));
    global_bar.set_style(global_style);

    let file_bar = mp.add(ProgressBar::new(0));
    file_bar.set_style(file_style);

    let file_bar_clone = file_bar.clone();
    let global_bar_clone = global_bar.clone();
    let last_file = Arc::new(Mutex::new(None));

    archiver.with_progress(move |event: &ProgressEvent| {
        let mut last = last_file.lock().unwrap();
        let is_new = last.as_ref() != Some(&event.file_path);
        if is_new {
            *last = Some(event.file_path.clone());
            file_bar_clone.set_length(event.total_size);
            let name = event
                .file_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            file_bar_clone.set_message(name);
            file_bar_clone.set_position(0);
        }

        file_bar_clone.set_position(event.bytes_written);

        if event.is_completed {
            global_bar_clone.inc(1);
            if global_bar_clone.position() >= total_files {
                file_bar_clone.finish_and_clear();
                global_bar_clone.finish_with_message("Done!");
            }
        }
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut logger_builder = env_logger::Builder::from_default_env();
    if cli.verbose {
        logger_builder.filter_level(log::LevelFilter::Debug);
    } else {
        logger_builder.filter_level(log::LevelFilter::Info);
    }
    logger_builder.init();

    match cli.command {
        Commands::Pack {
            input,
            output,
            press,
        } => {
            let output = output.unwrap_or_else(|| {
                let mut name = input
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "archive".to_string());
                name.push_str(".eaf");
                PathBuf::from(name)
            });

            info!("Scanning {}...", input.display());
            let items = scan_path(&input).context("Failed to scan input path")?;
            info!("Found {} items.", items.len());

            let is_update = output.exists();
            let file_count = items
                .iter()
                .filter(|i| i.metadata.kind == eaf_core::ItemKind::File)
                .count() as u64;

            if is_update {
                info!("Updating existing archive {}...", output.display());
                let mut archiver = Archiver::new(&output).with_compression(press.into());
                archiver = setup_progress_callback(archiver, file_count, cli.verbose);
                archiver.update(&items).context("Failed to update items")?;
            } else {
                info!("Packing into {}...", output.display());
                let mut archiver = Archiver::new(&output).with_compression(press.into());
                archiver = setup_progress_callback(archiver, file_count, cli.verbose);
                archiver
                    .archive(&items)
                    .context("Failed to archive items")?;
            }
            info!("Done!");
        }
        Commands::List { input } => {
            let items = eaf_core::list_items(&input).context("Failed to list items")?;

            println!(
                "{:<5} {:<10} {:<10} {:<12} {:<12} {:<6} {}",
                "ID", "Parent", "Kind", "Uncompressed", "Compressed", "Ratio", "Name"
            );
            println!("{}", "-".repeat(80));

            let mut total_files = 0;
            let mut total_uncompressed = 0u64;

            for item in items {
                let id = item.id.unwrap_or(0);
                let parent = item.parent_id;
                let kind = item.kind;
                let name = item.name.clone();
                let raw_size = item.size;
                let comp_size = item.compressed_size;

                if kind == eaf_core::ItemKind::File {
                    total_files += 1;
                    total_uncompressed += raw_size as u64;
                }

                let (kind_str, color_code) = match kind {
                    eaf_core::ItemKind::File => ("File", "\x1b[32m"), // Green
                    eaf_core::ItemKind::Folder => ("Folder", "\x1b[34m"), // Blue
                    eaf_core::ItemKind::Symlink => ("Symlink", "\x1b[36m"), // Cyan
                };

                let ratio_str = if kind == eaf_core::ItemKind::File && raw_size > 0 {
                    format!("{:.1}%", (comp_size as f64 / raw_size as f64) * 100.0)
                } else {
                    "-".to_string()
                };

                let raw_size_str = if kind == eaf_core::ItemKind::File {
                    format_bytes(raw_size as u64)
                } else {
                    "-".to_string()
                };

                let comp_size_str = if kind == eaf_core::ItemKind::File {
                    format_bytes(comp_size as u64)
                } else {
                    "-".to_string()
                };

                println!(
                    "{:<5} {:<10} {}{:<10}\x1b[0m {:<12} {:<12} {:<6} {}",
                    id, parent, color_code, kind_str, raw_size_str, comp_size_str, ratio_str, name
                );
            }

            println!("{}", "-".repeat(80));
            let disk_size = std::fs::metadata(&input).map(|m| m.len()).unwrap_or(0);

            let space_saved = if total_uncompressed > 0 {
                let saved = total_uncompressed.saturating_sub(disk_size);
                (saved as f64 / total_uncompressed as f64) * 100.0
            } else {
                0.0
            };

            let ratio = if total_uncompressed > 0 {
                (disk_size as f64 / total_uncompressed as f64) * 100.0
            } else {
                0.0
            };

            println!(
                "Summary: {} Files | Total Uncompressed: {} | Actual Disk Size: {} | Ratio: {:.1}% | Saved: {:.1}%",
                total_files,
                format_bytes(total_uncompressed),
                format_bytes(disk_size),
                ratio,
                space_saved
            );
        }
        Commands::Unpack {
            input,
            output,
            file,
        } => {
            let is_stdout = output.as_ref().map_or(false, |o| o.to_str() == Some("-"));

            if is_stdout {
                if let Some(id) = file {
                    let archiver = Archiver::new(&input);
                    let mut stdout = std::io::stdout();
                    archiver
                        .extract_single_to_writer(id, &mut stdout)
                        .context("Failed to unpack file to stdout")?;
                } else {
                    return Err(anyhow::anyhow!(
                        "Piping to stdout is only supported for individual files (--file ID)"
                    ));
                }
            } else {
                let output_dir = output.unwrap_or_else(|| PathBuf::from("."));
                let file_count = if let Some(_) = file {
                    1u64
                } else {
                    let items = eaf_core::list_items(&input).context("Failed to list items")?;
                    items
                        .iter()
                        .filter(|i| i.kind == eaf_core::ItemKind::File)
                        .count() as u64
                };

                let mut archiver = Archiver::new(&input);
                archiver = setup_progress_callback(archiver, file_count, cli.verbose);

                if let Some(id) = file {
                    info!("Unpacking file ID {} into {}...", id, output_dir.display());
                    archiver
                        .extract_single(id, &output_dir)
                        .context("Failed to unpack file")?;
                } else {
                    info!("Unpacking into {}...", output_dir.display());
                    archiver
                        .extract_all(&output_dir)
                        .context("Failed to unpack archive")?;
                }
                info!("Done!");
            }
        }
    }

    Ok(())
}
