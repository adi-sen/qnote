use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::{style::{Color, Modifier, Style}, text::{Line, Span}};

use crate::config::ThemeConfig;

const INDENT_LOOKUP: [&str; 11] = [
	"",
	"  ",
	"    ",
	"      ",
	"        ",
	"          ",
	"            ",
	"              ",
	"                ",
	"                  ",
	"                    ",
];

pub fn markdown_to_lines(markdown: &str, theme: &ThemeConfig) -> Vec<Line<'static>> {
	if markdown.is_empty() {
		return Vec::new();
	}

	let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
	let parser = Parser::new_ext(markdown, opts);

	let interpreter = Interpreter::new(theme);
	interpreter.process(parser)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Context {
	Normal,
	CodeBlock,
	Blockquote,
	ListItem,
	Heading(HeadingLevel),
}

struct StyleStack {
	base:      Style,
	modifiers: Vec<Style>,
}

impl StyleStack {
	fn new(base: Style) -> Self { Self { base, modifiers: Vec::with_capacity(4) } }

	fn push(&mut self, style: Style) { self.modifiers.push(style); }

	fn pop(&mut self) { self.modifiers.pop(); }

	fn current(&self) -> Style { self.modifiers.iter().fold(self.base, |acc, s| acc.patch(*s)) }
}

struct Interpreter<'a> {
	output:          Vec<Line<'static>>,
	current_line:    Vec<Span<'static>>,
	style_stack:     StyleStack,
	theme:           &'a ThemeConfig,
	context_stack:   Vec<Context>,
	list_depth:      usize,
	needs_prefix:    bool,
	paragraph_ended: bool,
}

impl<'a> Interpreter<'a> {
	fn new(theme: &'a ThemeConfig) -> Self {
		Self {
			output: Vec::with_capacity(50),
			current_line: Vec::with_capacity(10),
			style_stack: StyleStack::new(Style::default()),
			theme,
			context_stack: vec![Context::Normal],
			list_depth: 0,
			needs_prefix: false,
			paragraph_ended: false,
		}
	}

	fn context(&self) -> Context { *self.context_stack.last().unwrap_or(&Context::Normal) }

	fn push_context(&mut self, ctx: Context) { self.context_stack.push(ctx); }

	fn pop_context(&mut self) {
		if self.context_stack.len() > 1 {
			self.context_stack.pop();
		}
	}

	fn emit_span(&mut self, text: String) {
		if !text.is_empty() {
			self.current_line.push(Span::styled(text, self.style_stack.current()));
		}
	}

	fn flush_line(&mut self) {
		// Only flush if there's content to flush
		if !self.current_line.is_empty() {
			self.output.push(Line::from(std::mem::take(&mut self.current_line)));
		}
	}

	fn process(mut self, parser: Parser<'_>) -> Vec<Line<'static>> {
		for event in parser {
			self.handle_event(event);
		}
		self.flush_line();
		self.output
	}

	fn handle_event(&mut self, event: Event<'_>) {
		match event {
			Event::Start(tag) => self.handle_start_tag(tag),
			Event::End(tag) => self.handle_end_tag(tag),
			Event::Text(text) => self.handle_text(text.into_string()),
			Event::Code(code) => self.handle_inline_code(code.into_string()),
			Event::SoftBreak => self.flush_line(),
			Event::HardBreak => self.flush_line(),
			Event::Rule => self.handle_rule(),
			Event::TaskListMarker(checked) => self.handle_task_marker(checked),
			_ => {}
		}
	}

	fn handle_start_tag(&mut self, tag: Tag<'_>) {
		match tag {
			Tag::Paragraph => {
				if !matches!(self.context(), Context::ListItem) {
					// Add blank line between paragraphs
					if self.paragraph_ended {
						self.flush_line();
						self.output.push(Line::from(vec![]));
						self.paragraph_ended = false;
					} else {
						self.flush_line();
					}
				}
			}
			Tag::Heading { level, .. } => {
				self.flush_line();
				self.paragraph_ended = false;
				self.push_context(Context::Heading(level));
				let color = match level {
					HeadingLevel::H1 => *self.theme.h1,
					HeadingLevel::H2 => *self.theme.h2,
					HeadingLevel::H3 => *self.theme.h3,
					_ => *self.theme.h4_h6,
				};
				self.style_stack.push(Style::default().fg(color).add_modifier(Modifier::BOLD));
			}
			Tag::BlockQuote(_) => {
				self.flush_line();
				self.paragraph_ended = false;
				self.push_context(Context::Blockquote);
				self.style_stack.push(Style::default().fg(*self.theme.blockquote).add_modifier(Modifier::ITALIC));
			}
			Tag::CodeBlock(_) => {
				self.flush_line();
				self.paragraph_ended = false;
				self.push_context(Context::CodeBlock);
				self.style_stack.push(Style::default().fg(*self.theme.code_block));
			}
			Tag::List(_) => {
				if self.list_depth == 0 {
					self.flush_line();
					self.paragraph_ended = false;
				}
				self.list_depth += 1;
			}
			Tag::Item => {
				self.flush_line();
				self.push_context(Context::ListItem);
				self.needs_prefix = true;
			}
			Tag::Strong => {
				self.style_stack.push(Style::default().fg(*self.theme.strong).add_modifier(Modifier::BOLD));
			}
			Tag::Emphasis => {
				self.style_stack.push(Style::default().fg(*self.theme.emphasis).add_modifier(Modifier::ITALIC));
			}
			Tag::Strikethrough => {
				self.style_stack.push(Style::default().fg(*self.theme.strikethrough).add_modifier(Modifier::CROSSED_OUT));
			}
			Tag::Link { .. } => {
				self.style_stack.push(Style::default().fg(*self.theme.link).add_modifier(Modifier::UNDERLINED));
				self.emit_span("[".into());
			}
			Tag::Image { .. } => {
				self.emit_span("[Image: ".into());
			}
			_ => {}
		}
	}

	fn handle_end_tag(&mut self, tag: TagEnd) {
		match tag {
			TagEnd::Paragraph => {
				if !matches!(self.context(), Context::ListItem | Context::Blockquote) {
					self.flush_line();
					self.paragraph_ended = true;
				}
			}
			TagEnd::Heading(_) => {
				self.flush_line();
				self.style_stack.pop();
				self.pop_context();
			}
			TagEnd::BlockQuote(_) => {
				self.flush_line();
				self.style_stack.pop();
				self.pop_context();
			}
			TagEnd::CodeBlock => {
				self.flush_line();
				self.style_stack.pop();
				self.pop_context();
			}
			TagEnd::List(_) => {
				self.list_depth = self.list_depth.saturating_sub(1);
				if self.list_depth == 0 {
					self.flush_line();
				}
			}
			TagEnd::Item => {
				self.flush_line();
				self.pop_context();
			}
			TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough => {
				self.style_stack.pop();
			}
			TagEnd::Link => {
				self.emit_span("]".into());
				self.style_stack.pop();
			}
			TagEnd::Image => {
				self.emit_span("]".into());
			}
			_ => {}
		}
	}

	fn handle_text(&mut self, text: String) {
		if self.needs_prefix && matches!(self.context(), Context::ListItem) {
			let depth = self.list_depth.saturating_sub(1).min(INDENT_LOOKUP.len() - 1);
			let indent = INDENT_LOOKUP[depth];
			self.current_line.push(Span::raw(indent));
			self.current_line.push(Span::raw("• "));
			self.needs_prefix = false;
		}

		match self.context() {
			Context::CodeBlock => {
				// Handle code blocks more efficiently by processing line by line
				let mut first = true;
				for line in text.split('\n') {
					if !first {
						self.flush_line();
					}
					self.current_line.push(Span::raw("  "));
					self.current_line.push(Span::styled(line.to_string(), self.style_stack.current()));
					first = false;
				}
			}
			Context::Blockquote => {
				self.current_line.push(Span::raw("│ "));
				self.emit_span(text);
			}
			_ => {
				self.emit_span(text);
			}
		}
	}

	fn handle_inline_code(&mut self, code: String) {
		let style = Style::default().fg(*self.theme.code);
		self.current_line.push(Span::raw("`"));
		self.current_line.push(Span::styled(code, style));
		self.current_line.push(Span::raw("`"));
	}

	fn handle_rule(&mut self) {
		self.flush_line();
		const RULE: &str = "────────────────────────────────────────────────────────────────────────────────";
		self.output.push(Line::from(Span::styled(RULE, Style::default().fg(Color::DarkGray))));
	}

	fn handle_task_marker(&mut self, checked: bool) {
		if self.needs_prefix {
			let depth = self.list_depth.saturating_sub(1).min(INDENT_LOOKUP.len() - 1);
			let indent = INDENT_LOOKUP[depth];
			let marker = if checked { "[✓] " } else { "[ ] " };
			self.current_line.push(Span::raw(indent));
			self.current_line.push(Span::raw(marker));
			self.needs_prefix = false;
		}
	}
}
