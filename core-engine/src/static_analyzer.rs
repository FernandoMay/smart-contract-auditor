use proc_macro2::Span;
use syn::{
    visit::{self, Visit},
    ExprMethodCall, File, ItemFn, Macro,
};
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

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn label(&self) -> &'static str {
        match self {
            Severity::Low => "LOW",
            Severity::Medium => "MEDIUM",
            Severity::High => "HIGH",
            Severity::Critical => "CRITICAL",
        }
    }
}

fn line_of(span: Span) -> usize {
    span.start().line
}

impl StaticAnalyzer {
    pub fn new() -> Self {
        Self {
            vulnerabilities: Vec::new(),
        }
    }

    /// Analyze source code as text (testable without touching the filesystem).
    pub fn analyze_source(&mut self, content: &str) -> Result<(), syn::Error> {
        let ast = syn::parse_file(content)?;
        self.visit_file(&ast);
        Ok(())
    }

    pub fn analyze_file(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        self.analyze_source(&content)?;
        Ok(())
    }
}

impl<'ast> Visit<'ast> for StaticAnalyzer {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if node.sig.unsafety.is_some() {
            self.vulnerabilities.push(Vulnerability {
                name: "Uso de código inseguro (unsafe)".to_string(),
                description: "Se ha detectado el uso de 'unsafe', lo cual puede introducir vulnerabilidades de memoria.".to_string(),
                line: line_of(node.sig.ident.span()),
                severity: Severity::Medium,
            });
        }

        visit::visit_item_fn(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        let method = node.method.to_string();
        if method == "unwrap" || method == "expect" {
            self.vulnerabilities.push(Vulnerability {
                name: format!("Llamada a .{method}()"),
                description: "Puede provocar un panic si el valor es Err/None; manejar el error explícitamente.".to_string(),
                line: line_of(node.method.span()),
                severity: Severity::Low,
            });
        }

        visit::visit_expr_method_call(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        let last = node.path.segments.last();
        if last.map(|segment| segment.ident == "panic").unwrap_or(false) {
            self.vulnerabilities.push(Vulnerability {
                name: "Llamada a panic!".to_string(),
                description: "Un panic aborta la ejecución; en contratos puede dejar fondos bloqueados.".to_string(),
                line: line_of(last.map(|segment| segment.ident.span()).unwrap_or_else(Span::call_site)),
                severity: Severity::Low,
            });
        }

        visit::visit_macro(self, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unsafe_fn_with_line() {
        let mut analyzer = StaticAnalyzer::new();
        analyzer.analyze_source("pub unsafe fn danger() {}").unwrap();
        assert_eq!(analyzer.vulnerabilities.len(), 1);
        assert!(analyzer.vulnerabilities[0].name.contains("unsafe"));
        assert_eq!(analyzer.vulnerabilities[0].line, 1);
    }

    #[test]
    fn detects_unwrap_and_panic() {
        let mut analyzer = StaticAnalyzer::new();
        analyzer
            .analyze_source("fn f() {\n    let x = result.unwrap();\n    if x > 0 { panic!(\"boom\") }\n}")
            .unwrap();
        assert_eq!(analyzer.vulnerabilities.len(), 2);
        let lines: Vec<usize> = analyzer.vulnerabilities.iter().map(|v| v.line).collect();
        assert_eq!(lines, vec![2, 3]);
    }

    #[test]
    fn clean_source_has_no_findings() {
        let mut analyzer = StaticAnalyzer::new();
        analyzer
            .analyze_source("fn add(a: i32, b: i32) -> i32 { a + b }")
            .unwrap();
        assert!(analyzer.vulnerabilities.is_empty());
    }

    #[test]
    fn invalid_source_returns_error() {
        let mut analyzer = StaticAnalyzer::new();
        assert!(analyzer.analyze_source("fn broken( {").is_err());
    }
}
