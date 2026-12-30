use anyhow::Result;
use ratatui::{Terminal, crossterm::event::{self, Event, KeyEventKind}, layout::{Alignment, Constraint, Direction, Layout, Margin, Rect}, style::{Modifier, Style}, symbols::border, text::{Line, Span}, widgets::{Block, Borders, List, ListItem, Paragraph, Wrap}};

use super::{app::{App, Screen}, markdown::markdown_to_lines};
use crate::{db::Note, utils::format_date_short};

const LIST_BORDER_PADDING: u16 = 4;
const UI_PADDING: u16 = 1;
const HELP_SEARCH_MODE: &str = "^n/p navigate  ⏎ accept  ESC cancel";

pub fn run_app<B: ratatui::backend::Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
	loop {
		if app.needs_clear {
			terminal.clear()?;
			app.needs_clear = false;
		}

		app.tick_message();
		terminal.draw(|f| ui(f, app))?;

		if let Event::Key(key) = event::read()?
			&& key.kind == KeyEventKind::Press
		{
			let should_quit = match app.screen {
				Screen::List => app.handle_list_input(key.code, key.modifiers)?,
				Screen::SearchMode => app.handle_search_input(key.code, key.modifiers)?,
			};

			if should_quit {
				return Ok(());
			}
		}
	}
}

fn ui(f: &mut ratatui::Frame<'_>, app: &mut App) {
	let padded_area = f.area().inner(Margin { horizontal: UI_PADDING, vertical: 0 });
	let footer_height = calculate_footer_height(app, padded_area.width);

	let constraints = vec![Constraint::Min(0), Constraint::Length(footer_height)];

	let chunks = Layout::default().direction(Direction::Vertical).constraints(constraints).split(padded_area);
	render_split_view(f, app, chunks[0]);
	render_help(f, app, chunks[1]);

	// Render notification popup in bottom-right corner if there's a message
	if app.message.is_some() {
		render_notification_popup(f, app);
	}
}

fn calculate_footer_height(app: &mut App, width: u16) -> u16 {
	if app.screen == Screen::SearchMode {
		return 1;
	}

	if app.help_expanded {
		let help_text = app.get_help_text();
		let available_width = width as usize;
		if help_text.len() <= available_width {
			1
		} else {
			let mut lines = 1;
			let mut remaining = help_text.len();
			while remaining > available_width {
				lines += 1;
				remaining = remaining.saturating_sub(available_width);
			}
			lines.min(3)
		}
	} else {
		1
	}
}

fn render_notification_popup(f: &mut ratatui::Frame<'_>, app: &App) {
	if let Some(msg) = &app.message {
		let theme = &app.config.theme;

		// Calculate popup dimensions based on message length
		let msg_len = msg.len() as u16;
		let popup_width = (msg_len + 4).min(60); // padding + max width
		let popup_height = 3;

		// Position in bottom-right corner
		let area = f.area();
		let popup_x = area.width.saturating_sub(popup_width + 2);
		let popup_y = area.height.saturating_sub(popup_height + 1);

		let popup_area = Rect { x: popup_x, y: popup_y, width: popup_width, height: popup_height };

		// Create popup with border
		let block = Block::default()
			.borders(Borders::ALL)
			.border_set(border::ROUNDED)
			.border_style(Style::default().fg(*theme.metadata));

		let paragraph =
			Paragraph::new(msg.as_str()).style(Style::default().fg(*theme.text)).block(block).alignment(Alignment::Center);

		f.render_widget(paragraph, popup_area);
	}
}

fn highlight_title(text: &str, indices: &[usize], theme: &crate::config::ThemeConfig) -> Vec<Span<'static>> {
	if indices.is_empty() {
		return vec![Span::raw(text.to_string())];
	}

	let chars: Vec<char> = text.chars().collect();
	let mut spans = Vec::with_capacity(indices.len() * 2 + 1);
	let mut sorted_indices = indices.to_vec();
	sorted_indices.sort_unstable();
	sorted_indices.dedup();

	let highlight_style = Style::default().fg(*theme.search_highlight).add_modifier(Modifier::BOLD);
	let mut last_idx = 0;

	for &idx in &sorted_indices {
		if idx >= chars.len() {
			break;
		}
		if idx > last_idx {
			spans.push(Span::raw(chars[last_idx..idx].iter().collect::<String>()));
		}
		spans.push(Span::styled(chars[idx].to_string(), highlight_style));
		last_idx = idx + 1;
	}

	if last_idx < chars.len() {
		spans.push(Span::raw(chars[last_idx..].iter().collect::<String>()));
	}

	spans
}

fn build_tags_str(tags: &[String]) -> String {
	if tags.is_empty() {
		return String::new();
	}
	let mut s = String::with_capacity(tags.iter().map(|t| t.len() + 2).sum::<usize>());
	for tag in tags {
		s.push_str(" #");
		s.push_str(tag);
	}
	s
}

/// Applies text color to spans, preserving search highlights
fn apply_text_color(
	spans: Vec<Span<'static>>,
	text_color: ratatui::style::Color,
	highlight_color: ratatui::style::Color,
) -> Vec<Span<'static>> {
	spans
		.into_iter()
		.map(|span| {
			if span.style.fg == Some(highlight_color) {
				span
			} else {
				Span::styled(span.content, Style::default().fg(text_color))
			}
		})
		.collect()
}

fn render_split_view(f: &mut ratatui::Frame<'_>, app: &mut App, area: Rect) {
	#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
	let list_percent = (app.config.ui.split_ratio * 100.0) as u16;

	let chunks = Layout::default()
		.direction(Direction::Horizontal)
		.constraints([Constraint::Percentage(list_percent), Constraint::Percentage(100 - list_percent)])
		.split(area);

	render_list(f, app, chunks[0]);
	render_preview(f, app, chunks[1]);
}

struct ListItemParams<'a> {
	note:          &'a Note,
	idx:           usize,
	is_hovered:    bool,
	is_selected:   bool,
	has_search:    bool,
	match_indices: &'a [Vec<usize>],
	list_width:    usize,
	theme:         &'a crate::config::ThemeConfig,
	wrap_titles:   bool,
	show_preview:  bool,
	preview_style: crate::config::PreviewStyle,
}

fn create_list_item(params: ListItemParams<'_>) -> ListItem<'static> {
	let ListItemParams {
		note,
		idx,
		is_hovered,
		is_selected,
		has_search,
		match_indices,
		list_width,
		theme,
		wrap_titles,
		show_preview,
		preview_style,
	} = params;

	let date_str = format_date_short(&note.updated_at);
	let clean_title = note.title.trim_start_matches('#').trim();

	const INDICATOR_WIDTH: usize = 2;
	let available_width = list_width.saturating_sub(INDICATOR_WIDTH);

	// Determine colors
	let text_color = if is_selected || is_hovered { theme.text } else { theme.unselected_text };
	let preview_color = theme.metadata;

	// Create indicator span
	let indicator = if is_hovered && is_selected {
		Span::styled("▎ ", Style::default().fg(*theme.active_indicator).add_modifier(Modifier::BOLD))
	} else if is_hovered {
		Span::styled("▎ ", Style::default().fg(*theme.hover_indicator).add_modifier(Modifier::BOLD))
	} else if is_selected {
		Span::styled("▎ ", Style::default().fg(*theme.selection_indicator).add_modifier(Modifier::BOLD))
	} else {
		Span::raw("  ")
	};

	let mut lines = Vec::new();

	// Title line(s) with wrapping
	if wrap_titles && clean_title.len() > available_width {
		// Word-wrap the title across multiple lines
		let words: Vec<&str> = clean_title.split_whitespace().collect();
		let mut current_line = String::new();
		let mut title_lines: Vec<String> = Vec::new();

		for word in words {
			if current_line.is_empty() {
				current_line.push_str(word);
			} else if current_line.len() + 1 + word.len() <= available_width {
				current_line.push(' ');
				current_line.push_str(word);
			} else {
				title_lines.push(current_line);
				current_line = word.to_string();
			}
		}
		if !current_line.is_empty() {
			title_lines.push(current_line);
		}

		// Build tags string if present
		let tags_str = build_tags_str(&note.tags);

		// Render title lines with highlighting if needed
		for (line_idx, title_line) in title_lines.iter().enumerate() {
			let line_indicator = if line_idx == 0 {
				if is_hovered && is_selected {
					Span::styled("▎ ", Style::default().fg(*theme.active_indicator).add_modifier(Modifier::BOLD))
				} else if is_hovered {
					Span::styled("▎ ", Style::default().fg(*theme.hover_indicator).add_modifier(Modifier::BOLD))
				} else if is_selected {
					Span::styled("▎ ", Style::default().fg(*theme.selection_indicator).add_modifier(Modifier::BOLD))
				} else {
					Span::raw("  ")
				}
			} else {
				Span::raw("  ")
			};
			let mut spans = vec![line_indicator];

			let title_spans = if has_search && idx < match_indices.len() {
				let title_indices = &match_indices[idx];
				if title_indices.is_empty() {
					vec![Span::styled(title_line.to_string(), Style::default().fg(*text_color))]
				} else {
					let highlighted = highlight_title(title_line, title_indices, theme);
					apply_text_color(highlighted, *text_color, *theme.search_highlight)
				}
			} else {
				vec![Span::styled(title_line.to_string(), Style::default().fg(*text_color))]
			};

			spans.extend(title_spans);

			// Add tags and date on the first line if they fit
			if line_idx == 0 {
				let mut used_width = title_line.len();

				// Try to add tags if present
				if !tags_str.is_empty() && used_width + tags_str.len() + date_str.len() + 1 < available_width {
					spans.push(Span::styled(tags_str.clone(), Style::default().fg(*theme.metadata).add_modifier(Modifier::DIM)));
					used_width += tags_str.len();
				}

				// Add date if it fits
				let spacing_needed = available_width.saturating_sub(used_width);
				if spacing_needed > date_str.len() {
					spans.push(Span::raw(" ".repeat(spacing_needed.saturating_sub(date_str.len()))));
					spans.push(Span::styled(date_str.clone(), Style::default().fg(*theme.metadata)));
				}
			}

			lines.push(Line::from(spans));
		}
	} else {
		// Single line title (truncate if necessary)
		// Build tags string if present
		let tags_str = build_tags_str(&note.tags);

		// Calculate available space for title considering tags and date
		let overhead = date_str.len() + tags_str.len() + 2;
		let title_display = if clean_title.len() > available_width.saturating_sub(overhead) {
			let max_title = available_width.saturating_sub(overhead + 1);
			format!("{}…", &clean_title[..max_title.min(clean_title.len())])
		} else {
			clean_title.to_string()
		};

		// Calculate lengths before moving strings
		let tags_len = tags_str.len();
		let date_len = date_str.len();
		let title_len = title_display.len();

		let title_spans = if has_search && idx < match_indices.len() {
			let title_indices = &match_indices[idx];
			if title_indices.is_empty() {
				vec![Span::styled(title_display, Style::default().fg(*text_color))]
			} else {
				let highlighted = highlight_title(&title_display, title_indices, theme);
				apply_text_color(highlighted, *text_color, *theme.search_highlight)
			}
		} else {
			vec![Span::styled(title_display, Style::default().fg(*text_color))]
		};

		let mut spans = vec![indicator];
		spans.extend(title_spans);

		// Add tags inline if present
		if !tags_str.is_empty() {
			spans.push(Span::styled(tags_str, Style::default().fg(*theme.metadata).add_modifier(Modifier::DIM)));
		}
		let spacing = available_width.saturating_sub(title_len + tags_len + date_len);
		spans.push(Span::raw(" ".repeat(spacing)));
		spans.push(Span::styled(date_str, Style::default().fg(*theme.metadata)));

		lines.push(Line::from(spans));
	}

	// Add content preview line
	use crate::config::PreviewStyle;
	if show_preview
		&& preview_style != PreviewStyle::None
		&& let Some(first_line) = note.content.lines().find(|l| !l.trim().is_empty())
	{
		let prefix = match preview_style {
			PreviewStyle::Corner => "⎿ ",
			PreviewStyle::Bar => "▎ ",
			PreviewStyle::Arrow => "› ",
			PreviewStyle::Dotted => "┈ ",
			PreviewStyle::Indent => "  ",
			PreviewStyle::None => unreachable!(),
		};

		let trimmed = first_line.trim();
		let max_len = available_width.saturating_sub(prefix.len() + 1);
		let text = if trimmed.len() > max_len { format!("{}…", &trimmed[..max_len]) } else { trimmed.to_string() };

		lines.push(Line::from(vec![
			Span::styled(prefix, Style::default().fg(*preview_color)),
			Span::styled(text, Style::default().fg(*preview_color).add_modifier(Modifier::DIM)),
		]));
	}

	ListItem::new(lines)
}

fn render_list(f: &mut ratatui::Frame<'_>, app: &mut App, area: Rect) {
	let list_width = area.width.saturating_sub(LIST_BORDER_PADDING) as usize;
	let has_search = app.search.is_active();
	let current_idx = app.list_state.selected();
	let theme = &app.config.theme;
	let wrap_titles = app.config.ui.wrap_titles;
	let show_preview = app.config.ui.show_content_preview;
	let preview_style = app.config.ui.list_preview_style;

	let items: Vec<ListItem<'_>> = app
		.notes
		.iter()
		.enumerate()
		.map(|(idx, note)| {
			create_list_item(ListItemParams {
				note,
				idx,
				is_hovered: current_idx == Some(idx),
				is_selected: note.id.is_some_and(|id| app.is_note_selected(id)),
				has_search,
				match_indices: &app.search.match_indices,
				list_width,
				theme,
				wrap_titles,
				show_preview,
				preview_style,
			})
		})
		.collect();

	let title = if app.screen == Screen::SearchMode {
		format!("Search: {}_", app.search.input_buffer)
	} else if app.search.is_active() {
		format!("Notes (search: {})", app.search.query)
	} else {
		"Notes".to_string()
	};

	let stats = if !app.selection.is_empty() {
		format!("{} notes • {} selected", app.notes.len(), app.selection.len())
	} else if app.search.is_active() {
		format!("{} matches", app.notes.len())
	} else {
		format!("{} notes • {}", app.notes.len(), app.sort_mode.name())
	};

	let title_style =
		if app.screen == Screen::SearchMode { Style::default().fg(*theme.hover_indicator) } else { Style::default() };

	let list = List::new(items)
		.block(
			Block::default()
				.borders(Borders::ALL)
				.border_set(border::ROUNDED)
				.title(Span::styled(title, title_style))
				.title_bottom(Span::styled(stats, Style::default().fg(*theme.metadata))),
		)
		.highlight_style(Style::default())
		.highlight_symbol("");

	f.render_stateful_widget(list, area, &mut app.list_state);
}

fn render_preview(f: &mut ratatui::Frame<'_>, app: &mut App, area: Rect) {
	let theme = &app.config.theme;
	let overlay_color = Style::default().fg(*theme.metadata);

	let note = app.list_state.selected().and_then(|i| app.notes.get(i));
	if let Some(note) = note {
		let tags_and_date = if note.tags.is_empty() {
			format_date_short(&note.updated_at)
		} else {
			format!("{} • {}", note.tags.join(", "), format_date_short(&note.updated_at))
		};

		let clean_title = note.title.trim_start_matches('#').trim();
		let teal_bold = Style::default().fg(*theme.hover_indicator).add_modifier(Modifier::BOLD);
		let box_color = Style::default().fg(*theme.metadata);

		// Create header lines with configurable box style
		let mut header_lines = Vec::new();
		let title_width = clean_title.len();

		use crate::config::BoxStyle;
		let (tl, tr, bl, br, h, v) = match app.config.ui.preview_box_style {
			BoxStyle::Rounded => ("╭", "╮", "╰", "╯", "─", "│"),
			BoxStyle::Double => ("╔", "╗", "╚", "╝", "═", "║"),
			BoxStyle::Simple => ("┌", "┐", "└", "┘", "─", "│"),
			BoxStyle::None => ("", "", "", "", "", ""),
		};

		if app.config.ui.preview_box_style == BoxStyle::None {
			header_lines.push(Line::from(vec![Span::raw("  "), Span::styled(clean_title, teal_bold)]));
		} else {
			let box_top = format!("{tl}{}{tr}", h.repeat(title_width + 2));
			let box_bottom = format!("{bl}{}{br}", h.repeat(title_width + 2));
			header_lines.push(Line::from(vec![Span::raw("  "), Span::styled(box_top, box_color)]));
			header_lines.push(Line::from(vec![
				Span::raw("  "),
				Span::styled(format!("{v} "), box_color),
				Span::styled(clean_title, teal_bold),
				Span::styled(format!(" {v}"), box_color),
			]));
			header_lines.push(Line::from(vec![Span::raw("  "), Span::styled(box_bottom, box_color)]));
		}

		header_lines.push(Line::from(vec![Span::raw("  "), Span::styled(tags_and_date, overlay_color)]));

		// Add metadata line if present
		if !note.metadata.is_empty() {
			// Build metadata string directly without intermediate Vec
			let mut metadata_str = String::with_capacity(note.metadata.len() * 20);
			for (i, (k, v)) in note.metadata.iter().enumerate() {
				if i > 0 {
					metadata_str.push(' ');
				}
				metadata_str.push_str(k);
				metadata_str.push(':');
				metadata_str.push_str(v);
			}
			header_lines.push(Line::from(vec![Span::raw("  "), Span::styled(metadata_str, overlay_color)]));
		}

		// Add separator between header and content
		if app.config.ui.preview_separator {
			// Use dynamic width based on available area, accounting for padding and
			// borders
			let separator_width = (area.width.saturating_sub(6)) as usize;
			header_lines.push(Line::from(vec![
				Span::raw("  "),
				Span::styled("─".repeat(separator_width), Style::default().fg(*theme.metadata)),
			]));
		} else {
			header_lines.push(Line::from(""));
		}

		// Use cache for markdown rendering
		let cache_key = (note.id.unwrap_or(0), note.updated_at.unix_timestamp());
		let markdown_lines = app.markdown_cache.get_or_render(cache_key, || markdown_to_lines(&note.content, theme));

		let content_lines = header_lines
			.into_iter()
			.chain(markdown_lines.iter().map(|line| {
				// Pre-allocate for better performance
				let mut padded_spans = Vec::with_capacity(line.spans.len() + 1);
				padded_spans.push(Span::raw("  "));
				padded_spans.extend(line.spans.iter().cloned());
				Line::from(padded_spans)
			}))
			.collect::<Vec<_>>();

		let note_idx = app.list_state.selected().unwrap_or(0) + 1;
		#[allow(clippy::cast_possible_truncation)]
		let content_height = content_lines.len() as u16;
		let visible_height = area.height.saturating_sub(3);

		let scroll_indicator = if app.preview_scroll > 0 {
			let max_scroll = content_height.saturating_sub(visible_height);
			let scroll_pct = (app.preview_scroll * 100).checked_div(max_scroll).unwrap_or(0).min(100);
			format!(" ↓{scroll_pct}%")
		} else {
			String::new()
		};

		let block = Block::default()
			.borders(Borders::ALL)
			.border_set(border::ROUNDED)
			.title(format!("Preview{scroll_indicator}"))
			.title_bottom(Span::styled(format!("{}/{}", note_idx, app.notes.len()), overlay_color));

		f.render_widget(
			Paragraph::new(content_lines).block(block).scroll((app.preview_scroll, 0)).wrap(Wrap { trim: false }),
			area,
		);
	} else {
		f.render_widget(
			Paragraph::new("No note selected")
				.block(Block::default().borders(Borders::ALL).border_set(border::ROUNDED).title("Preview"))
				.style(overlay_color),
			area,
		);
	}
}

/// Finds a safe split point in a string that doesn't break UTF-8 character
/// boundaries. Returns the byte index of the last space before max_bytes, or a
/// safe char boundary.
fn safe_truncate(text: &str, max_bytes: usize) -> usize {
	if text.len() <= max_bytes {
		return text.len();
	}

	let safe_boundary = text.floor_char_boundary(max_bytes);
	if safe_boundary > 0 { text[..safe_boundary].rfind(' ').unwrap_or(safe_boundary) } else { safe_boundary }
}

fn render_help(f: &mut ratatui::Frame<'_>, app: &mut App, area: Rect) {
	let theme = &app.config.theme;
	let help_color = Style::default().fg(*theme.metadata);

	let lines = match app.screen {
		Screen::List => {
			let help_text = app.get_help_text();
			let available_width = area.width as usize;

			if !app.help_expanded {
				// Collapsed mode: show single line with ". more" hint
				let full_text = format!("{} • . more", help_text);
				if full_text.len() <= available_width {
					vec![Line::from(Span::styled(full_text, help_color))]
				} else {
					let truncate_at = available_width.saturating_sub(8);
					let break_point = safe_truncate(&help_text, truncate_at);
					vec![Line::from(Span::styled(format!("{} . more", &help_text[..break_point]), help_color))]
				}
			} else {
				// Expanded mode: wrap across multiple lines with ". collapse" at end
				let full_text = format!("{} • . collapse", help_text);
				let mut lines = Vec::new();
				let mut remaining = full_text.as_str();
				while !remaining.is_empty() {
					if remaining.len() <= available_width {
						lines.push(Line::from(Span::styled(remaining.to_string(), help_color)));
						break;
					}
					let split_at = safe_truncate(remaining, available_width);
					lines.push(Line::from(Span::styled(remaining[..split_at].to_string(), help_color)));
					remaining = remaining[split_at..].trim_start();
				}
				lines
			}
		}
		Screen::SearchMode => vec![Line::from(Span::styled(HELP_SEARCH_MODE, help_color))],
	};

	f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), area);
}
