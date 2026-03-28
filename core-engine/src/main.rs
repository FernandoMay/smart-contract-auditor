use clap::Parser;
use std::path::PathBuf;

mod static_analyzer;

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

fn main() {
    let args = Args::parse();

    println!("Iniciando auditoría para: {:?}", args.path);
    println!("Lenguaje detectado: {}", args.language);

    if args.fuzz {
        println!("Fuzzing habilitado. Preparando entorno...");
    }

    // Aquí se llamaría a los módulos de análisis estático y fuzzing
    println!("Análisis completado. Generando reporte...");
}
