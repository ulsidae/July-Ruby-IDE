use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize, Clone)]
pub struct HighlightSpan {
    pub start: usize,
    pub end: usize,
    pub tag: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct IdeStateSnapshot {
    pub title: String,
    pub ruby_path: String,
    pub status: String,
    pub is_running: bool,
    pub editor_font_size: i32,
    pub terminal_font_size: i32,
    pub terminal_detached: bool,
    pub suggestion_count: usize,
}

#[wasm_bindgen]
pub struct JulyRubyIdeWasm {
    title: String,
    ruby_path: String,
    status_mode: String,
    is_running: bool,
    editor_font_size: i32,
    terminal_font_size: i32,
    terminal_detached: bool,
    suggestions: Vec<String>,
    categories: Vec<(Vec<&'static str>, &'static str)>,
}

#[wasm_bindgen]
impl JulyRubyIdeWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(ruby_path: Option<String>) -> Self {
        let ruby_keywords = vec![
            "def", "class", "module",
            "if", "elsif", "else", "unless",
            "case", "when", "then",
            "while", "until", "for", "in",
            "do", "end",
            "return", "yield",
            "break", "next", "redo", "retry",
            "begin", "rescue", "ensure", "raise",
            "super", "self",
            "nil", "true", "false",
            "and", "or", "not",
        ];

        let ruby_oop = vec![
            "initialize",
            "attr_reader", "attr_writer", "attr_accessor",
            "public", "private", "protected",
            "include", "extend", "prepend",
        ];

        let ruby_io = vec![
            "puts", "print", "p",
            "gets", "chomp",
            "format", "sprintf",
        ];

        let ruby_enumerable = vec![
            "each",
            "each_with_index",
            "each_with_object",
            "map",
            "collect",
            "select",
            "filter",
            "reject",
            "find",
            "find_all",
            "reduce",
            "inject",
            "any?",
            "all?",
            "none?",
            "one?",
            "count",
            "first",
            "take",
            "drop",
            "sort",
            "sort_by",
            "group_by",
            "flat_map",
            "zip",
        ];

        let ruby_string = vec![
            "length", "size", "empty?",
            "include?",
            "split", "join", "strip",
            "start_with?", "end_with?",
            "upcase", "downcase", "capitalize",
            "replace", "sub", "gsub",
            "chars", "bytes",
        ];

        let ruby_array = vec![
            "push", "pop",
            "shift", "unshift",
            "slice", "concat",
            "reverse", "reverse!",
            "uniq", "uniq!",
            "compact", "compact!",
            "flatten", "flatten!",
            "index", "rindex",
            "first", "last",
        ];

        let ruby_hash = vec![
            "keys", "values",
            "fetch",
            "has_key?", "key?", "value?",
            "merge", "merge!",
            "delete",
            "each_key", "each_value", "each_pair",
        ];

        let ruby_numeric = vec![
            "times",
            "upto",
            "downto",
            "step",
            "even?",
            "odd?",
            "zero?",
            "positive?",
            "negative?",
            "abs",
            "round",
            "floor",
            "ceil",
        ];

        let ruby_conversion = vec![
            "to_i",
            "to_s",
            "to_a",
        ];

        let ruby_proc = vec![
            "Proc",
            "lambda",
            "proc",
            "call",
        ];

        let ruby_misc = vec![
            "require",
            "require_relative",
            "load",
            "loop",
            "defined?",
        ];

        let categories: Vec<(Vec<&'static str>, &'static str)> = vec![
            (ruby_keywords, "keyword"),
            (ruby_oop, "oop"),
            (ruby_io, "io"),
            (ruby_enumerable, "enumerable"),
            (ruby_string, "string_method"),
            (ruby_array, "array_method"),
            (ruby_hash, "hash_method"),
            (ruby_numeric, "numeric"),
            (ruby_conversion, "conversion"),
            (ruby_proc, "proc"),
            (ruby_misc, "misc"),
        ];

        let mut set = BTreeSet::new();
        for (words, _) in &categories {
            for &w in words {
                set.insert(w.to_string());
            }
        }

        let resolved_ruby = match ruby_path {
            Some(p) if !p.trim().is_empty() => p.trim().to_string(),
            _ => "ruby (wasm/bridge)".to_string(),
        };

        Self {
            title: "July Ruby IDE - by ulsidae".to_string(),
            ruby_path: resolved_ruby,
            status_mode: "Ready".to_string(),
            is_running: false,
            editor_font_size: 12,
            terminal_font_size: 10,
            terminal_detached: false,
            suggestions: set.into_iter().collect(),
            categories,
        }
    }

    pub fn get_all_suggestions(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.suggestions).unwrap()
    }

    pub fn get_suggestions(&self, prefix: &str) -> JsValue {
        let trimmed = prefix.trim();
        if trimmed.is_empty() {
            return serde_wasm_bindgen::to_value(&Vec::<String>::new()).unwrap();
        }
        let matched: Vec<String> = self
            .suggestions
            .iter()
            .filter(|item| item.starts_with(trimmed))
            .cloned()
            .collect();
        serde_wasm_bindgen::to_value(&matched).unwrap()
    }

    pub fn tokenize_highlights(&self, code: &str) -> JsValue {
        let mut spans: Vec<HighlightSpan> = Vec::new();

        // ("..." or '...')
        if let Ok(re) = Regex::new(r#""(?:\\.|[^"\\])*"|'(?:\\.|[^\'\\])*'"#) {
            for m in re.find_iter(code) {
                spans.push(HighlightSpan {
                    start: code[..m.start()].chars().count(),
                    end: code[..m.end()].chars().count(),
                    tag: "string".to_string(),
                });
            }
        }

        // (#...)
        if let Ok(re) = Regex::new(r"#.*") {
            for m in re.find_iter(code) {
                spans.push(HighlightSpan {
                    start: code[..m.start()].chars().count(),
                    end: code[..m.end()].chars().count(),
                    tag: "comment".to_string(),
                });
            }
        }

        // (Numbers)
        if let Ok(re) = Regex::new(r"\b(?:0x[0-9a-fA-F]+|\d+(?:\.\d+)?)\b") {
            for m in re.find_iter(code) {
                spans.push(HighlightSpan {
                    start: code[..m.start()].chars().count(),
                    end: code[..m.end()].chars().count(),
                    tag: "number".to_string(),
                });
            }
        }

        // ( Keywords & Methods (?![\w!?=]) )
        for (words, tag) in &self.categories {
            for &word in words {
                let pat = format!(
                    r"(?m)(?:^|[^A-Za-z0-9_?!]){}(?:$|[^A-Za-z0-9_!?=])",
                    regex::escape(word)
                );
                if let Ok(re) = Regex::new(&pat) {
                    for m in re.find_iter(code) {
                        let matched_str = m.as_str();
                        if let Some(rel_idx) = matched_str.find(word) {
                            let abs_start = m.start() + rel_idx;
                            let abs_end = abs_start + word.len();
                            spans.push(HighlightSpan {
                                start: code[..abs_start].chars().count(),
                                end: code[..abs_end].chars().count(),
                                tag: (*tag).to_string(),
                            });
                        }
                    }
                }
            }
        }

        // (Constant)
        if let Ok(re) = Regex::new(r"\b[A-Z][A-Za-z0-9_]*\b") {
            for m in re.find_iter(code) {
                spans.push(HighlightSpan {
                    start: code[..m.start()].chars().count(),
                    end: code[..m.end()].chars().count(),
                    tag: "constant".to_string(),
                });
            }
        }

        serde_wasm_bindgen::to_value(&spans).unwrap()
    }

    pub fn prepare_ruby_script(&self, code: &str) -> String {
        format!("$stdout.sync = true\n$stderr.sync = true\n{}", code)
    }

    pub fn change_editor_font(&mut self, delta: i32) -> i32 {
        self.editor_font_size = (self.editor_font_size + delta).max(8);
        self.editor_font_size
    }

    pub fn change_terminal_font(&mut self, delta: i32) -> i32 {
        self.terminal_font_size = (self.terminal_font_size + delta).max(6);
        self.terminal_font_size
    }

    pub fn toggle_detach_terminal(&mut self) -> bool {
        self.terminal_detached = !self.terminal_detached;
        self.terminal_detached
    }

    pub fn set_terminal_detached(&mut self, detached: bool) {
        self.terminal_detached = detached;
    }

    pub fn mark_running(&mut self) {
        self.is_running = true;
        self.status_mode = "Running".to_string();
    }

    pub fn mark_ready(&mut self) {
        self.is_running = false;
        self.status_mode = "Ready".to_string();
    }

    pub fn mark_error(&mut self) {
        self.is_running = false;
        self.status_mode = "Error".to_string();
    }

    pub fn get_status_text(&self) -> String {
        format!("Ruby: {} | {}", self.ruby_path, self.status_mode)
    }

    pub fn get_snapshot(&self) -> JsValue {
        let snap = IdeStateSnapshot {
            title: self.title.clone(),
            ruby_path: self.ruby_path.clone(),
            status: self.get_status_text(),
            is_running: self.is_running,
            editor_font_size: self.editor_font_size,
            terminal_font_size: self.terminal_font_size,
            terminal_detached: self.terminal_detached,
            suggestion_count: self.suggestions.len(),
        };
        serde_wasm_bindgen::to_value(&snap).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ide_state_and_vocabulary() {
        let mut ide = JulyRubyIdeWasm::new(Some("ruby.wasm".to_string()));
        assert_eq!(ide.suggestions.len(), 147);
        assert!(ide.suggestions.contains(&"each_with_index".to_string()));
        assert!(ide.suggestions.contains(&"puts".to_string()));

        assert_eq!(ide.change_editor_font(2), 14);
        assert_eq!(ide.change_editor_font(-20), 8); // Minimum font size is 8

        assert_eq!(ide.change_terminal_font(2), 12);
        assert_eq!(ide.change_terminal_font(-20), 6); // Minimum font size is 6

        ide.mark_running();
        assert_eq!(ide.get_status_text(), "Ruby: ruby.wasm | Running");

        ide.mark_ready();
        assert_eq!(ide.get_status_text(), "Ruby: ruby.wasm | Ready");

        assert!(ide.prepare_ruby_script("puts 1").starts_with("$stdout.sync = true"));
    }
}
