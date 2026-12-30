use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BoxStyle {
	/// Rounded corners: ╭─╮ │ │ ╰─╯
	Rounded,
	/// Double lines: ╔═╗ ║ ║ ╚═╝
	Double,
	/// Simple lines: ┌─┐ │ │ └─┘
	Simple,
	/// No box, just title
	None,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PreviewStyle {
	/// Corner bracket: ⎿ content
	Corner,
	/// Vertical bar: ▎ content (matches indicator)
	Bar,
	/// Right arrow: › content
	Arrow,
	/// Dotted line: ┈ content
	Dotted,
	/// Just indent: content (2 spaces)
	Indent,
	/// No preview line
	None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
	/// List pane width (0.1-0.9). Example: 0.3 = 30% list, 70% preview
	#[serde(default = "default_split_ratio")]
	pub split_ratio:                    f32,
	#[serde(default = "default_message_duration_secs")]
	pub message_duration_secs:          u64,
	#[serde(default = "default_preview_scroll_step")]
	pub preview_scroll_step:            u16,
	#[serde(default = "default_preview_max_scroll_buffer")]
	pub preview_max_scroll_buffer:      u16,
	#[serde(default = "default_header_lines")]
	pub header_lines:                   u16,
	#[serde(default = "default_max_markdown_formatting_buffer")]
	pub max_markdown_formatting_buffer: u16,
	/// Show content preview in note list (default: true)
	#[serde(default = "default_show_content_preview")]
	pub show_content_preview:           bool,
	/// Wrap long titles in note list (default: true)
	#[serde(default = "default_wrap_titles")]
	pub wrap_titles:                    bool,
	/// Preview pane title box style (default: double)
	#[serde(default = "default_preview_box_style")]
	pub preview_box_style:              BoxStyle,
	/// Show separator line between header and content (default: true)
	#[serde(default = "default_preview_separator")]
	pub preview_separator:              bool,
	/// Content preview line style in note list (default: arrow)
	#[serde(default = "default_list_preview_style")]
	pub list_preview_style:             PreviewStyle,
}

const fn default_split_ratio() -> f32 { 0.4 }

const fn default_message_duration_secs() -> u64 { 3 }

const fn default_preview_scroll_step() -> u16 { 3 }

const fn default_preview_max_scroll_buffer() -> u16 { 10 }

const fn default_header_lines() -> u16 { 3 }

const fn default_max_markdown_formatting_buffer() -> u16 { 10 }

const fn default_show_content_preview() -> bool { true }

const fn default_wrap_titles() -> bool { true }

fn default_preview_box_style() -> BoxStyle { BoxStyle::Double }

const fn default_preview_separator() -> bool { true }

fn default_list_preview_style() -> PreviewStyle { PreviewStyle::Arrow }

impl Default for UiConfig {
	fn default() -> Self {
		Self {
			split_ratio:                    default_split_ratio(),
			message_duration_secs:          default_message_duration_secs(),
			preview_scroll_step:            default_preview_scroll_step(),
			preview_max_scroll_buffer:      default_preview_max_scroll_buffer(),
			header_lines:                   default_header_lines(),
			max_markdown_formatting_buffer: default_max_markdown_formatting_buffer(),
			show_content_preview:           default_show_content_preview(),
			wrap_titles:                    default_wrap_titles(),
			preview_box_style:              default_preview_box_style(),
			preview_separator:              default_preview_separator(),
			list_preview_style:             default_list_preview_style(),
		}
	}
}
