use anyhow::Result;
use colored::Colorize;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Cell, Color, Table};
use serde::Serialize;

use super::OutputFormat;

/// Table data for rendering
pub struct TableData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl TableData {
    pub fn new(headers: Vec<&str>) -> Self {
        Self {
            headers: headers.into_iter().map(String::from).collect(),
            rows: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }
}

/// Output printer with format support
pub struct Printer {
    format: OutputFormat,
    color: bool,
}

impl Printer {
    pub fn new(format: OutputFormat, color: bool) -> Self {
        Self { format, color }
    }

    /// Print a single item
    pub fn print<T: Serialize>(&self, item: &T) -> Result<()> {
        match self.format {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string(item)?);
            }
            OutputFormat::JsonPretty => {
                println!("{}", serde_json::to_string_pretty(item)?);
            }
            OutputFormat::Yaml => {
                // For simplicity, use JSON in YAML-like format
                println!("{}", serde_json::to_string_pretty(item)?);
            }
            _ => {
                println!("{}", serde_json::to_string_pretty(item)?);
            }
        }
        Ok(())
    }

    /// Print a list of items
    pub fn print_list<T: Serialize>(&self, items: &[T]) -> Result<()> {
        match self.format {
            OutputFormat::Json => {
                println!("{}", serde_json::to_string(items)?);
            }
            OutputFormat::JsonPretty => {
                println!("{}", serde_json::to_string_pretty(items)?);
            }
            _ => {
                println!("{}", serde_json::to_string_pretty(items)?);
            }
        }
        Ok(())
    }

    /// Print table data
    pub fn print_table(&self, data: &TableData) -> Result<()> {
        match self.format {
            OutputFormat::Table => {
                if data.rows.is_empty() {
                    println!("{}", "No items found.".dimmed());
                    return Ok(());
                }

                let mut table = Table::new();
                table
                    .load_preset(UTF8_FULL)
                    .apply_modifier(UTF8_ROUND_CORNERS);

                // Add header
                let header_cells: Vec<Cell> = data
                    .headers
                    .iter()
                    .map(|h| {
                        if self.color {
                            Cell::new(h).fg(Color::Cyan)
                        } else {
                            Cell::new(h)
                        }
                    })
                    .collect();
                table.set_header(header_cells);

                // Add rows
                for row in &data.rows {
                    table.add_row(row);
                }

                println!("{table}");
            }
            OutputFormat::Json => {
                let json_rows: Vec<serde_json::Value> = data
                    .rows
                    .iter()
                    .map(|row| {
                        let mut obj = serde_json::Map::new();
                        for (i, header) in data.headers.iter().enumerate() {
                            let value = row.get(i).cloned().unwrap_or_default();
                            obj.insert(header.clone(), serde_json::Value::String(value));
                        }
                        serde_json::Value::Object(obj)
                    })
                    .collect();
                println!("{}", serde_json::to_string(&json_rows)?);
            }
            OutputFormat::JsonPretty => {
                let json_rows: Vec<serde_json::Value> = data
                    .rows
                    .iter()
                    .map(|row| {
                        let mut obj = serde_json::Map::new();
                        for (i, header) in data.headers.iter().enumerate() {
                            let value = row.get(i).cloned().unwrap_or_default();
                            obj.insert(header.clone(), serde_json::Value::String(value));
                        }
                        serde_json::Value::Object(obj)
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&json_rows)?);
            }
            OutputFormat::Quiet => {
                for row in &data.rows {
                    if let Some(first) = row.first() {
                        println!("{}", first);
                    }
                }
            }
            OutputFormat::Tsv => {
                println!("{}", data.headers.join("\t"));
                for row in &data.rows {
                    println!("{}", row.join("\t"));
                }
            }
            OutputFormat::Csv => {
                println!("{}", data.headers.join(","));
                for row in &data.rows {
                    let escaped: Vec<String> = row
                        .iter()
                        .map(|v| {
                            if v.contains(',') || v.contains('"') || v.contains('\n') {
                                format!("\"{}\"", v.replace('"', "\"\""))
                            } else {
                                v.clone()
                            }
                        })
                        .collect();
                    println!("{}", escaped.join(","));
                }
            }
            OutputFormat::Yaml => {
                for row in &data.rows {
                    println!("---");
                    for (i, header) in data.headers.iter().enumerate() {
                        let value = row.get(i).cloned().unwrap_or_default();
                        println!("{}: {}", header, value);
                    }
                }
            }
        }
        Ok(())
    }

    /// Print success message
    pub fn success(&self, message: &str) {
        if self.format == OutputFormat::Table {
            if self.color {
                println!("{} {}", "✓".green(), message.green());
            } else {
                println!("✓ {}", message);
            }
        } else if self.format == OutputFormat::Json || self.format == OutputFormat::JsonPretty {
            let output = serde_json::json!({
                "status": "success",
                "message": message
            });
            if self.format == OutputFormat::JsonPretty {
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
            } else {
                println!("{}", serde_json::to_string(&output).unwrap());
            }
        }
    }

    /// Print error message
    pub fn error(&self, message: &str) {
        if self.format == OutputFormat::Table {
            if self.color {
                eprintln!("{} {}", "✗".red(), message.red());
            } else {
                eprintln!("✗ {}", message);
            }
        } else if self.format == OutputFormat::Json || self.format == OutputFormat::JsonPretty {
            let output = serde_json::json!({
                "status": "error",
                "message": message
            });
            if self.format == OutputFormat::JsonPretty {
                eprintln!("{}", serde_json::to_string_pretty(&output).unwrap());
            } else {
                eprintln!("{}", serde_json::to_string(&output).unwrap());
            }
        }
    }

    /// Print warning message
    pub fn warning(&self, message: &str) {
        if self.format == OutputFormat::Table {
            if self.color {
                eprintln!("{} {}", "!".yellow(), message.yellow());
            } else {
                eprintln!("! {}", message);
            }
        }
    }

    /// Print info message
    pub fn info(&self, message: &str) {
        if self.format == OutputFormat::Table {
            if self.color {
                println!("{} {}", "ℹ".blue(), message);
            } else {
                println!("ℹ {}", message);
            }
        }
    }

    /// Get the output format
    pub fn format(&self) -> OutputFormat {
        self.format
    }

    /// Check if using JSON output (for AI agents)
    pub fn is_json(&self) -> bool {
        matches!(self.format, OutputFormat::Json | OutputFormat::JsonPretty)
    }
}
