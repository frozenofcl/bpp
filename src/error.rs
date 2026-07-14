use crate::token::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCode {
    E0001, // Unexpected token / Syntax Error
    E0002, // Unterminated string or character literal
    E0024, // Cannot assign to immutable variable
    E0101, // Type mismatch
    E0104, // Identifier not found
}

impl ErrorCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ErrorCode::E0001 => "E0001",
            ErrorCode::E0002 => "E0002",
            ErrorCode::E0024 => "E0024",
            ErrorCode::E0101 => "E0101",
            ErrorCode::E0104 => "E0104",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Label {
    pub span: Span,
    pub message: String,
    pub is_primary: bool, // Primary labels get "^^^", secondary get "---"
}

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub line_num: usize,
    pub original_line: String,
    pub suggested_line: String,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub code: ErrorCode,
    pub title: String,
    pub file_path: String,
    pub labels: Vec<Label>,
    pub why: String,
    pub fix_hint: String,
    pub suggestion: Option<Suggestion>,
}

impl Diagnostic {
    pub fn new(
        code: ErrorCode,
        title: impl Into<String>,
        file_path: impl Into<String>,
        why: impl Into<String>,
        fix_hint: impl Into<String>,
    ) -> Self {
        Self {
            code,
            title: title.into(),
            file_path: file_path.into(),
            labels: Vec::new(),
            why: why.into(),
            fix_hint: fix_hint.into(),
            suggestion: None,
        }
    }

    pub fn with_label(mut self, span: Span, message: impl Into<String>, is_primary: bool) -> Self {
        self.labels.push(Label {
            span,
            message: message.into(),
            is_primary,
        });
        self
    }

    pub fn with_suggestion(
        mut self,
        line_num: usize,
        original_line: impl Into<String>,
        suggested_line: impl Into<String>,
    ) -> Self {
        self.suggestion = Some(Suggestion {
            line_num,
            original_line: original_line.into(),
            suggested_line: suggested_line.into(),
        });
        self
    }

    /// Renders the diagnostic to a formatted string.
    pub fn render(&self, source: &str) -> String {
        let mut out = String::new();
        
        // 1. Title
        out.push_str(&format!("Error[{}]: {}\n", self.code.as_str(), self.title));
        
        // 2. Source file line indicator
        // We find the line of the first label
        let main_line = self.labels.first().map(|l| l.span.line).unwrap_or(1);
        let main_col = self.labels.first().map(|l| l.span.column).unwrap_or(1);
        out.push_str(&format!("  --> {}:{}:{}\n", self.file_path, main_line, main_col));
        
        // Split source into lines
        let source_lines: Vec<&str> = source.lines().collect();

        // 3. Highlighted code block
        if !self.labels.is_empty() {
            out.push_str("   |\n");
            
            // Sort labels by line number so we display them sequentially
            let mut sorted_labels = self.labels.clone();
            sorted_labels.sort_by_key(|l| l.span.line);

            for label in sorted_labels {
                let line_idx = label.span.line.saturating_sub(1);
                if line_idx < source_lines.len() {
                    let source_line = source_lines[line_idx];
                    let line_num_str = format!("{:2}", label.span.line);
                    
                    // Print the code line
                    out.push_str(&format!(" {} | {}\n", line_num_str, source_line));
                    
                    // Print the underline/pointer line
                    out.push_str("    | ");
                    
                    // Calculate spacing
                    let col_idx = label.span.column.saturating_sub(1);
                    for _ in 0..col_idx {
                        out.push(' ');
                    }
                    
                    // Calculate pointer width
                    let span_len = std::cmp::max(1, label.span.end.saturating_sub(label.span.start));
                    let pointer_char = if label.is_primary { '^' } else { '-' };
                    
                    for _ in 0..span_len {
                        out.push(pointer_char);
                    }
                    
                    // Print the message
                    out.push_str(&format!(" {}\n", label.message));
                }
            }
            out.push_str("   |\n\n");
        }

        // 4. Why this happened
        out.push_str("Why this happened:\n");
        for line in self.why.lines() {
            out.push_str(&format!("  {}\n", line));
        }
        out.push('\n');

        // 5. How to fix it
        out.push_str("How to fix it:\n");
        for line in self.fix_hint.lines() {
            out.push_str(&format!("  {}\n", line));
        }
        out.push('\n');

        // 6. Suggestion Diff
        if let Some(sugg) = &self.suggestion {
            out.push_str("Suggested code change:\n");
            out.push_str(&format!("  --> {}:{}\n", self.file_path, sugg.line_num));
            out.push_str("   |\n");
            out.push_str(&format!(" {} | -   {}\n", sugg.line_num, sugg.original_line.trim_end()));
            out.push_str(&format!(" {} | +   {}\n", sugg.line_num, sugg.suggested_line.trim_end()));
            out.push_str("   |\n");
        }

        out
    }
}
