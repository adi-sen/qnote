//! String and date formatting utilities.

use time::{OffsetDateTime, macros::format_description};

const FORMAT_SHORT: &[time::format_description::FormatItem<'_>] = format_description!("[month repr:short] [day]");
const FORMAT_FULL: &[time::format_description::FormatItem<'_>] =
	format_description!("[year]-[month]-[day] [hour]:[minute]");
const FORMAT_DATE: &[time::format_description::FormatItem<'_>] = format_description!("[year]-[month]-[day]");

pub fn sanitize_filename(title: &str) -> String { title.replace('/', "-").replace(' ', "_") }

pub fn format_date_short(dt: &OffsetDateTime) -> String {
	dt.format(&FORMAT_SHORT).unwrap_or_else(|_| "Invalid date".to_string())
}

pub fn format_date_full(dt: &OffsetDateTime) -> String {
	dt.format(&FORMAT_FULL).unwrap_or_else(|_| "Invalid date".to_string())
}

pub fn format_date_only(dt: &OffsetDateTime) -> String {
	dt.format(&FORMAT_DATE).unwrap_or_else(|_| "Invalid date".to_string())
}
