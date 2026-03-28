use syn::{visit::{self, Visit}, File, ItemFn};
use std::fs;
use std::path::Path;

pub struct StaticAnalyzer {
    pub vulnerabilities: Vec<Vulnerability>,
}

#[derive(Debug)]
pub struct Vulnerability {
    pub name: String,
    pub description: String,
    pub line: usize,
    pub severity: Severity,
}

#[derive(Debug)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl StaticAnalyzer {
    pub fn new() -> Self {
        Self {
            vulnerabilities: Vec::new(),
        }
    }

    pub fn analyze_file(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let ast = syn::parse_file(&content)?;
        
        self.visit_file(&ast);
        Ok(())
    }
}

impl<'ast> Visit<'ast> for StaticAnalyzer {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        // Ejemplo: Buscar funciones que usen 'unsafe' o patrones sospechosos
        if node.sig.unsafety.is_some() {
            self.vulnerabilities.push(Vulnerability {
                name: "Uso de código inseguro (unsafe)".to_string(),
                description: "Se ha detectado el uso de 'unsafe', lo cual puede introducir vulnerabilidades de memoria.".to_string(),
                line: 0, // En una implementación real, se obtendría la línea del AST
                severity: Severity::Medium,
            });
        }
        
        visit::visit_item_fn(self, node);
    }
}
