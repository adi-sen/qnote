use std::ops::Deref;

use ratatui::style::Color;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Wrapper for Color with custom serde implementation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColor(Color);

impl ThemeColor {
	const fn new(color: Color) -> Self { Self(color) }
}

impl Deref for ThemeColor {
	type Target = Color;

	fn deref(&self) -> &Self::Target { &self.0 }
}

impl From<ThemeColor> for Color {
	fn from(tc: ThemeColor) -> Self { tc.0 }
}

impl Serialize for ThemeColor {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		let hex = color_to_hex(self.0);
		serializer.serialize_str(&hex)
	}
}

impl<'de> Deserialize<'de> for ThemeColor {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		let s = String::deserialize(deserializer)?;
		let color = parse_color(&s).map_err(serde::de::Error::custom)?;
		Ok(Self(color))
	}
}

/// Theme configuration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ThemeConfig {
	// UI elements
	#[serde(default = "default_text")]
	pub text:                ThemeColor,
	#[serde(default = "default_unselected_text")]
	pub unselected_text:     ThemeColor,
	#[serde(default = "default_metadata")]
	pub metadata:            ThemeColor,
	#[serde(default = "default_hover_indicator")]
	pub hover_indicator:     ThemeColor,
	#[serde(default = "default_selection_indicator")]
	pub selection_indicator: ThemeColor,
	#[serde(default = "default_active_indicator")]
	pub active_indicator:    ThemeColor,
	#[serde(default = "default_search_highlight")]
	pub search_highlight:    ThemeColor,

	// Markdown - Headings
	#[serde(default = "default_h1")]
	pub h1:    ThemeColor,
	#[serde(default = "default_h2")]
	pub h2:    ThemeColor,
	#[serde(default = "default_h3")]
	pub h3:    ThemeColor,
	#[serde(default = "default_h4_h6")]
	pub h4_h6: ThemeColor,

	// Markdown - Code
	#[serde(default = "default_code")]
	pub code:       ThemeColor,
	#[serde(default = "default_code_block")]
	pub code_block: ThemeColor,

	// Markdown - Text styles
	#[serde(default = "default_link")]
	pub link:          ThemeColor,
	#[serde(default = "default_emphasis")]
	pub emphasis:      ThemeColor,
	#[serde(default = "default_strong")]
	pub strong:        ThemeColor,
	#[serde(default = "default_strikethrough")]
	pub strikethrough: ThemeColor,
	#[serde(default = "default_blockquote")]
	pub blockquote:    ThemeColor,
}

// Tokyo Night defaults
const fn default_text() -> ThemeColor { ThemeColor::new(Color::Rgb(0xc0, 0xca, 0xf5)) }
const fn default_unselected_text() -> ThemeColor { ThemeColor::new(Color::Rgb(0x56, 0x5f, 0x89)) }
const fn default_metadata() -> ThemeColor { ThemeColor::new(Color::Rgb(0x56, 0x5f, 0x89)) }
const fn default_hover_indicator() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7a, 0xa2, 0xf7)) }
const fn default_selection_indicator() -> ThemeColor { ThemeColor::new(Color::Rgb(0xe0, 0xaf, 0x68)) }
const fn default_active_indicator() -> ThemeColor { ThemeColor::new(Color::Rgb(0xff, 0x9e, 0x64)) }
const fn default_search_highlight() -> ThemeColor { ThemeColor::new(Color::Rgb(0xbb, 0x9a, 0xf7)) }
const fn default_h1() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7d, 0xcf, 0xff)) }
const fn default_h2() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7a, 0xa2, 0xf7)) }
const fn default_h3() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7d, 0xcf, 0xff)) }
const fn default_h4_h6() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7a, 0xa2, 0xf7)) }
const fn default_code() -> ThemeColor { ThemeColor::new(Color::Rgb(0x9e, 0xce, 0x6a)) }
const fn default_code_block() -> ThemeColor { ThemeColor::new(Color::Rgb(0x9e, 0xce, 0x6a)) }
const fn default_link() -> ThemeColor { ThemeColor::new(Color::Rgb(0x7a, 0xa2, 0xf7)) }
const fn default_emphasis() -> ThemeColor { ThemeColor::new(Color::Rgb(0xff, 0x9e, 0x64)) }
const fn default_strong() -> ThemeColor { ThemeColor::new(Color::Rgb(0xc0, 0xca, 0xf5)) }
const fn default_strikethrough() -> ThemeColor { ThemeColor::new(Color::Rgb(0x56, 0x5f, 0x89)) }
const fn default_blockquote() -> ThemeColor { ThemeColor::new(Color::Rgb(0x56, 0x5f, 0x89)) }

impl Default for ThemeConfig {
	fn default() -> Self { Self::tokyo_night() }
}

impl ThemeConfig {
	const fn tokyo_night() -> Self {
		Self {
			text:                default_text(),
			unselected_text:     default_unselected_text(),
			metadata:            default_metadata(),
			hover_indicator:     default_hover_indicator(),
			selection_indicator: default_selection_indicator(),
			active_indicator:    default_active_indicator(),
			search_highlight:    default_search_highlight(),
			h1:                  default_h1(),
			h2:                  default_h2(),
			h3:                  default_h3(),
			h4_h6:               default_h4_h6(),
			code:                default_code(),
			code_block:          default_code_block(),
			link:                default_link(),
			emphasis:            default_emphasis(),
			strong:              default_strong(),
			strikethrough:       default_strikethrough(),
			blockquote:          default_blockquote(),
		}
	}
}

fn parse_color(s: &str) -> Result<Color, String> {
	let s = s.trim();

	// Hex color: #RRGGBB or #RGB
	if let Some(stripped) = s.strip_prefix('#') {
		return parse_hex_color(stripped);
	}

	// RGB: rgb(r, g, b)
	if s.starts_with("rgb(") && s.ends_with(')') {
		return parse_rgb_color(&s[4..s.len() - 1]);
	}

	// Indexed: "10" or "255"
	if let Ok(idx) = s.parse::<u8>() {
		return Ok(Color::Indexed(idx));
	}

	// Named colors
	if s.eq_ignore_ascii_case("black") {
		return Ok(Color::Black);
	}
	if s.eq_ignore_ascii_case("red") {
		return Ok(Color::Red);
	}
	if s.eq_ignore_ascii_case("green") {
		return Ok(Color::Green);
	}
	if s.eq_ignore_ascii_case("yellow") {
		return Ok(Color::Yellow);
	}
	if s.eq_ignore_ascii_case("blue") {
		return Ok(Color::Blue);
	}
	if s.eq_ignore_ascii_case("magenta") {
		return Ok(Color::Magenta);
	}
	if s.eq_ignore_ascii_case("cyan") {
		return Ok(Color::Cyan);
	}
	if s.eq_ignore_ascii_case("gray") || s.eq_ignore_ascii_case("grey") {
		return Ok(Color::Gray);
	}
	if s.eq_ignore_ascii_case("darkgray") || s.eq_ignore_ascii_case("darkgrey") {
		return Ok(Color::DarkGray);
	}
	if s.eq_ignore_ascii_case("lightred") {
		return Ok(Color::LightRed);
	}
	if s.eq_ignore_ascii_case("lightgreen") {
		return Ok(Color::LightGreen);
	}
	if s.eq_ignore_ascii_case("lightyellow") {
		return Ok(Color::LightYellow);
	}
	if s.eq_ignore_ascii_case("lightblue") {
		return Ok(Color::LightBlue);
	}
	if s.eq_ignore_ascii_case("lightmagenta") {
		return Ok(Color::LightMagenta);
	}
	if s.eq_ignore_ascii_case("lightcyan") {
		return Ok(Color::LightCyan);
	}
	if s.eq_ignore_ascii_case("white") {
		return Ok(Color::White);
	}
	if s.eq_ignore_ascii_case("reset") {
		return Ok(Color::Reset);
	}

	Err(format!("Unknown color: '{s}'"))
}

fn parse_hex_nibble(c: u8) -> Result<u8, String> {
	match c {
		b'0'..=b'9' => Ok(c - b'0'),
		b'a'..=b'f' => Ok(c - b'a' + 10),
		b'A'..=b'F' => Ok(c - b'A' + 10),
		_ => Err(format!("Invalid hex character: {}", c as char)),
	}
}

fn parse_hex_color(hex: &str) -> Result<Color, String> {
	let bytes = hex.trim().as_bytes();
	if bytes.len() == 3 {
		let r = parse_hex_nibble(bytes[0])?;
		let g = parse_hex_nibble(bytes[1])?;
		let b = parse_hex_nibble(bytes[2])?;
		return Ok(Color::Rgb(r << 4 | r, g << 4 | g, b << 4 | b));
	}
	if bytes.len() == 6 {
		let r = parse_hex_nibble(bytes[0])? << 4 | parse_hex_nibble(bytes[1])?;
		let g = parse_hex_nibble(bytes[2])? << 4 | parse_hex_nibble(bytes[3])?;
		let b = parse_hex_nibble(bytes[4])? << 4 | parse_hex_nibble(bytes[5])?;
		return Ok(Color::Rgb(r, g, b));
	}
	Err(format!("Invalid hex color length: {} (expected 3 or 6)", bytes.len()))
}

fn parse_rgb_color(rgb: &str) -> Result<Color, String> {
	let parts: Vec<&str> = rgb.split(',').map(str::trim).collect();

	if parts.len() != 3 {
		return Err("RGB format must be: rgb(r, g, b)".to_string());
	}

	let r = parts[0].parse::<u8>().map_err(|e| format!("Invalid red value: {e}"))?;
	let g = parts[1].parse::<u8>().map_err(|e| format!("Invalid green value: {e}"))?;
	let b = parts[2].parse::<u8>().map_err(|e| format!("Invalid blue value: {e}"))?;

	Ok(Color::Rgb(r, g, b))
}

/// Convert Color to hex string for serialization
pub(super) fn color_to_hex(color: Color) -> std::borrow::Cow<'static, str> {
	match color {
		Color::Rgb(r, g, b) => std::borrow::Cow::Owned(format!("#{r:02x}{g:02x}{b:02x}")),
		Color::Black => std::borrow::Cow::Borrowed("black"),
		Color::Red => std::borrow::Cow::Borrowed("red"),
		Color::Green => std::borrow::Cow::Borrowed("green"),
		Color::Yellow => std::borrow::Cow::Borrowed("yellow"),
		Color::Blue => std::borrow::Cow::Borrowed("blue"),
		Color::Magenta => std::borrow::Cow::Borrowed("magenta"),
		Color::Cyan => std::borrow::Cow::Borrowed("cyan"),
		Color::Gray => std::borrow::Cow::Borrowed("gray"),
		Color::DarkGray => std::borrow::Cow::Borrowed("darkgray"),
		Color::LightRed => std::borrow::Cow::Borrowed("lightred"),
		Color::LightGreen => std::borrow::Cow::Borrowed("lightgreen"),
		Color::LightYellow => std::borrow::Cow::Borrowed("lightyellow"),
		Color::LightBlue => std::borrow::Cow::Borrowed("lightblue"),
		Color::LightMagenta => std::borrow::Cow::Borrowed("lightmagenta"),
		Color::LightCyan => std::borrow::Cow::Borrowed("lightcyan"),
		Color::White => std::borrow::Cow::Borrowed("white"),
		Color::Indexed(i) => std::borrow::Cow::Owned(i.to_string()),
		Color::Reset => std::borrow::Cow::Borrowed("reset"),
	}
}
