use clap::Parser;
use std::path::PathBuf;
use walkdir::WalkDir;

mod static_analyzer;

use static_analyzer::StaticAnalyzer;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Ruta al archivo o directorio del contrato inteligente
    #[arg(short, long)]
    path: PathBuf,

    /// Lenguaje del contrato (rust o cairo)
    #[arg(short, long, default_value = "rust")]
    language: String,

    /// Habilitar fuzzing
    #[arg(short, long, default_value_t = false)]
    fuzz: bool,
}

fn rust_files(path: &PathBuf) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.clone()];
    }
    WalkDir::new(path)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|candidate| candidate.extension().map(|ext| ext == "rs").unwrap_or(false))
        .collect()
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    println!("Iniciando auditoría para: {:?}", args.path);
    println!("Lenguaje detectado: {}", args.language);

    if args.fuzz {
        println!("Fuzzing habilitado. Preparando entorno...");
    }

    let files = rust_files(&args.path);
    let mut analyzer = StaticAnalyzer::new();
    let mut analyzed = 0;

    for file in &files {
        match analyzer.analyze_file(file) {
            Ok(()) => analyzed += 1,
            Err(error) => eprintln!("No se pudo analizar {:?}: {error}", file),
        }
    }

    println!("\nArchivos analizados: {analyzed}");
    if analyzer.vulnerabilities.is_empty() {
        println!("Sin hallazgos.");
    } else {
        println!("Hallazgos ({}):", analyzer.vulnerabilities.len());
        for vulnerability in &analyzer.vulnerabilities {
            println!(
                "  [{}] línea {}: {} - {}",
                vulnerability.severity.label(),
                vulnerability.line,
                vulnerability.name,
                vulnerability.description
            );
        }
    }
    println!("Análisis completado. Generando reporte...");

    Ok(())
}
