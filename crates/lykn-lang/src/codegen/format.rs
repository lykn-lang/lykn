//! JavaScript source text writer with indentation tracking.
//!
//! `JsWriter` accumulates output text while managing a two-space indentation
//! level. It lazily prepends indentation only when the first write after a
//! newline occurs.

use std::collections::HashMap;
use std::sync::Arc;

/// A callback used by package-aware callers to resolve literal module paths.
pub type ModuleSpecifierResolver = Arc<
    dyn Fn(&str, crate::reader::source_loc::Span) -> Result<Option<String>, crate::error::LyknError>
        + Send
        + Sync,
>;

/// A buffer that builds indented JavaScript source text.
pub struct JsWriter {
    buf: String,
    indent_level: usize,
    at_line_start: bool,
    invocations: HashMap<usize, bool>,
    invocation_helper_name: String,
    host_references: HashMap<usize, String>,
    module_specifier_resolver: Option<ModuleSpecifierResolver>,
}

impl JsWriter {
    /// Create a new writer with an empty buffer.
    pub fn new() -> Self {
        Self {
            buf: String::new(),
            indent_level: 0,
            at_line_start: true,
            invocations: HashMap::new(),
            invocation_helper_name: String::new(),
            host_references: HashMap::new(),
            module_specifier_resolver: None,
        }
    }

    pub(crate) fn with_invocations(
        invocations: HashMap<usize, bool>,
        invocation_helper_name: String,
        host_references: HashMap<usize, String>,
    ) -> Self {
        Self {
            invocations,
            invocation_helper_name,
            host_references,
            ..Self::new()
        }
    }

    pub(crate) fn take_invocation(
        &mut self,
        node: &crate::ast::sexpr::SExpr,
    ) -> Result<bool, crate::error::LyknError> {
        let address = node as *const _ as usize;
        let Some(consumed) = self.invocations.get_mut(&address) else {
            return Ok(false);
        };
        if *consumed {
            return Err(crate::codegen::host_invocation::invalid_request(
                "invocation request consumed more than once",
            ));
        }
        *consumed = true;
        Ok(true)
    }

    pub(crate) fn all_invocations_consumed(&self) -> bool {
        self.invocations.values().all(|consumed| *consumed)
    }

    pub(crate) fn write_invocation_helper_name(&mut self) {
        let name = self.invocation_helper_name.clone();
        self.write(&name);
    }

    pub(crate) fn with_module_specifier_resolver(
        mut self,
        resolver: ModuleSpecifierResolver,
    ) -> Self {
        self.module_specifier_resolver = Some(resolver);
        self
    }

    pub(crate) fn resolve_module_specifier(
        &mut self,
        specifier: &str,
        span: crate::reader::source_loc::Span,
    ) -> Result<Option<String>, crate::error::LyknError> {
        self.module_specifier_resolver
            .as_ref()
            .map_or(Ok(None), |resolver| resolver(specifier, span))
    }

    pub(crate) fn write_host_reference(
        &mut self,
        node: &crate::ast::sexpr::SExpr,
    ) -> Result<bool, crate::error::LyknError> {
        let address = node as *const _ as usize;
        if let Some(name) = self.host_references.get(&address).cloned() {
            self.write(&name);
            Ok(true)
        } else if node.host_reference().is_some() {
            Err(crate::codegen::host_references::invalid_reference(
                "unfinished reference escaped complete-unit lowering",
            ))
        } else {
            Ok(false)
        }
    }

    /// Write a string fragment. If at the start of a line, prepend indentation
    /// first.
    pub fn write(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        if self.at_line_start {
            for _ in 0..self.indent_level {
                self.buf.push_str("  ");
            }
            self.at_line_start = false;
        }
        self.buf.push_str(s);
    }

    /// Write a single character. If at the start of a line, prepend indentation
    /// first.
    pub fn write_char(&mut self, c: char) {
        if self.at_line_start {
            for _ in 0..self.indent_level {
                self.buf.push_str("  ");
            }
            self.at_line_start = false;
        }
        self.buf.push(c);
    }

    /// Group the text written since `start` when its first token is an object
    /// literal. `start` must be a byte boundary captured from this writer.
    pub(crate) fn group_if_starts_with_object(&mut self, start: usize) {
        if self
            .buf
            .get(start..)
            .is_some_and(|written| written.starts_with('{'))
        {
            self.buf.insert(start, '(');
            self.buf.push(')');
        }
    }

    pub(crate) fn position(&self) -> usize {
        self.buf.len()
    }

    /// Emit a newline character and mark the next write as line-start.
    pub fn newline(&mut self) {
        self.buf.push('\n');
        self.at_line_start = true;
    }

    /// Increase indentation by one level.
    pub fn indent(&mut self) {
        self.indent_level += 1;
    }

    /// Decrease indentation by one level.
    pub fn dedent(&mut self) {
        self.indent_level = self.indent_level.saturating_sub(1);
    }

    /// Write a semicolon followed by a newline.
    pub fn semicolon(&mut self) {
        self.write(";");
        self.newline();
    }

    /// Consume the writer and return the built string.
    pub fn finish(self) -> String {
        self.buf
    }
}

impl Default for JsWriter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_simple_text() {
        let mut w = JsWriter::new();
        w.write("hello");
        assert_eq!(w.finish(), "hello");
    }

    #[test]
    fn test_newline_and_indent() {
        let mut w = JsWriter::new();
        w.write("a");
        w.newline();
        w.indent();
        w.write("b");
        w.newline();
        w.dedent();
        w.write("c");
        assert_eq!(w.finish(), "a\n  b\nc");
    }

    #[test]
    fn test_semicolon() {
        let mut w = JsWriter::new();
        w.write("x = 1");
        w.semicolon();
        w.write("y = 2");
        w.semicolon();
        assert_eq!(w.finish(), "x = 1;\ny = 2;\n");
    }

    #[test]
    fn test_nested_indentation() {
        let mut w = JsWriter::new();
        w.write("if (x) {");
        w.newline();
        w.indent();
        w.write("if (y) {");
        w.newline();
        w.indent();
        w.write("z();");
        w.newline();
        w.dedent();
        w.write("}");
        w.newline();
        w.dedent();
        w.write("}");
        assert_eq!(w.finish(), "if (x) {\n  if (y) {\n    z();\n  }\n}");
    }

    #[test]
    fn test_dedent_does_not_underflow() {
        let mut w = JsWriter::new();
        w.dedent();
        w.dedent();
        w.write("ok");
        assert_eq!(w.finish(), "ok");
    }

    #[test]
    fn test_empty_write_is_noop() {
        let mut w = JsWriter::new();
        w.write("");
        w.write("a");
        assert_eq!(w.finish(), "a");
    }

    #[test]
    fn test_indent_at_start_of_buffer() {
        let mut w = JsWriter::new();
        w.indent();
        w.write("x");
        assert_eq!(w.finish(), "  x");
    }

    #[test]
    fn groups_only_new_object_led_text() {
        let mut w = JsWriter::new();
        w.write("prefix => ");
        let start = w.buf.len();
        w.write("{ value: 7 }[\"value\"]");
        w.group_if_starts_with_object(start);
        assert_eq!(w.finish(), "prefix => ({ value: 7 }[\"value\"])");
    }

    #[test]
    fn leaves_non_object_led_text_unchanged() {
        let mut w = JsWriter::new();
        w.write("prefix => ");
        let start = w.buf.len();
        w.write("x + 1");
        w.group_if_starts_with_object(start);
        assert_eq!(w.finish(), "prefix => x + 1");
    }
}
