use anyhow::Context;
use chrono::{DateTime, Local, Utc};
use clap::ValueEnum;
use comfy_table::{Table, presets::UTF8_FULL_CONDENSED};

use crate::model::{AppointmentDto, AttendanceDto, MemberDto, ReplyDto};
use serde::Serialize;

pub fn print_json(appointments: &[AppointmentDto], utc: bool) -> anyhow::Result<()> {
	if utc {
		let json = serde_json::to_string_pretty(appointments).context("Failed to serialize JSON")?;
		println!("{json}");
		return Ok(());
	}

	let converted: Vec<serde_json::Value> = appointments.iter().map(convert_appointment_times).collect::<anyhow::Result<Vec<_>>>()?;

	let json = serde_json::to_string_pretty(&converted).context("Failed to serialize JSON")?;
	println!("{json}");
	Ok(())
}

pub fn print_table(appointments: &[AppointmentDto], utc: bool) -> anyhow::Result<()> {
	let mut table = Table::new();
	table.load_style(UTF8_FULL_CONDENSED);
	table.set_header(vec!["ID", "Name", "Start", "End", "Location", "Remind Deadline", "Status Deadline", "Active", "Tags"]);

	for appointment in appointments {
		let id = appointment.id.map(|i| i.to_string()).unwrap_or_default();
		let name = appointment.name.as_deref().unwrap_or("");
		let start = format_datetime(appointment.start.as_deref(), appointment.timezone_id.as_deref(), utc);
		let end = format_datetime(appointment.end.as_deref(), appointment.timezone_id.as_deref(), utc);
		let location = appointment.location.as_ref().and_then(|l| l.name.as_deref()).unwrap_or("");
		let status_deadline = format_datetime(appointment.status_deadline.as_deref(), appointment.timezone_id.as_deref(), utc);
		let remind_deadline = format_datetime(appointment.remind_deadline.as_deref(), appointment.timezone_id.as_deref(), utc);
		let active = appointment.active.map(|a| if a { "yes" } else { "no" }).unwrap_or("");
		let tags: String = appointment.tags.iter().filter_map(|t| t.tag.as_deref()).collect::<Vec<_>>().join(", ");

		table.add_row(vec![&id, name, &start, &end, location, &remind_deadline, &status_deadline, active, &tags]);
	}

	println!("{table}");
	Ok(())
}

pub fn print_generic_json<T: Serialize>(items: &[T]) -> anyhow::Result<()> {
	println!("{}", serde_json::to_string_pretty(items).context("Failed to serialize JSON")?);
	Ok(())
}

pub fn print_members_table(items: &[MemberDto]) -> anyhow::Result<()> {
	let mut table = Table::new();
	table.load_style(UTF8_FULL_CONDENSED);
	table.set_header(vec!["Name", "Mail", "Phone"]);
	for item in items {
		table.add_row(vec![
			full_name(item.firstname.as_deref(), item.lastname.as_deref()),
			item.mail.clone().unwrap_or_default(),
			item.mobile_phone.clone().unwrap_or_default(),
		]);
	}
	println!("{table}");
	Ok(())
}

pub fn print_replies_table(items: &[ReplyDto]) -> anyhow::Result<()> {
	let mut table = Table::new();
	table.load_style(UTF8_FULL_CONDENSED);
	table.set_header(vec!["Name", "Mail", "Reply", "Comment", "Replied At"]);
	for item in items {
		let reply = item
			.reply
			.as_ref()
			.map(|value| value.to_possible_value().map(|possible| possible.get_name().to_ascii_uppercase()).unwrap_or_else(|| "UNKNOWN".into()))
			.unwrap_or_default();
		table.add_row(vec![
			full_name(item.km_user_first_name.as_deref(), item.km_user_last_name.as_deref()),
			item.km_user_email.clone().unwrap_or_default(),
			reply,
			item.reply_comment.clone().unwrap_or_default(),
			format_reply_datetime(item.replied_at.as_deref()),
		]);
	}
	println!("{table}");
	Ok(())
}

pub fn print_attendances_table(items: &[AttendanceDto]) -> anyhow::Result<()> {
	let mut table = Table::new();
	table.load_style(UTF8_FULL_CONDENSED);
	table.set_header(vec!["Name", "Mail", "Attending", "Comment"]);
	for item in items {
		table.add_row(vec![
			full_name(item.km_user_first_name.as_deref(), item.km_user_last_name.as_deref()),
			item.km_user_email.clone().unwrap_or_default(),
			item.attending.map(|x| if x { "yes" } else { "no" }).unwrap_or("").to_string(),
			item.comment.clone().unwrap_or_default(),
		]);
	}
	println!("{table}");
	Ok(())
}

fn full_name(first: Option<&str>, last: Option<&str>) -> String {
	format!("{} {}", first.unwrap_or(""), last.unwrap_or("")).trim().to_string()
}

fn format_reply_datetime(value: Option<&str>) -> String {
	value
		.map(|raw| {
			DateTime::parse_from_rfc3339(raw)
				.map(|datetime| datetime.with_timezone(&Local).format("%a %Y-%m-%d %H:%M %Z").to_string())
				.unwrap_or_else(|_| raw.to_string())
		})
		.unwrap_or_default()
}

fn format_datetime(dt_str: Option<&str>, timezone_id: Option<&str>, utc: bool) -> String {
	let Some(dt_str) = dt_str else {
		return String::new();
	};

	if utc {
		return dt_str.to_string();
	}

	convert_to_local(dt_str, timezone_id).unwrap_or_else(|| dt_str.to_string())
}

fn convert_to_local(dt_str: &str, timezone_id: Option<&str>) -> Option<String> {
	let dt = dt_str.parse::<DateTime<Utc>>().ok()?;
	let tz_name = timezone_id?;
	let tz: chrono_tz::Tz = tz_name.parse().ok().or_else(|| {
		eprintln!("Warning: Unknown timezone '{}', displaying as UTC", tz_name);
		None
	})?;
	let local = dt.with_timezone(&tz);
	Some(local.format("%a %Y-%m-%d %H:%M %Z").to_string())
}

fn convert_appointment_times(appointment: &AppointmentDto) -> anyhow::Result<serde_json::Value> {
	let mut value = serde_json::to_value(appointment).context("Failed to serialize appointment")?;

	if let serde_json::Value::Object(ref mut map) = value {
		let tz_id = appointment.timezone_id.as_deref();

		let datetimes = [
			("start", &appointment.start),
			("end", &appointment.end),
			("statusDeadline", &appointment.status_deadline),
			("remindDeadline", &appointment.remind_deadline),
			("createdAt", &appointment.created_at),
		];
		for (key, datetime) in datetimes {
			if let Some(converted) = datetime.as_deref().and_then(|raw| convert_to_local(raw, tz_id)) {
				map.insert(key.to_string(), converted.into());
			}
		}
		if let Some(converted) = appointment
			.meeting_point
			.as_ref()
			.and_then(|point| point.meeting_date_time.as_deref())
			.and_then(|raw| convert_to_local(raw, tz_id))
		{
			map["meetingPoint"]["meetingDateTime"] = converted.into();
		}
	}

	Ok(value)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// UC-002 | BR-004: Timezone Display Default
	#[test]
	fn uc002_convert_utc_to_zurich() {
		let result = convert_to_local("2026-03-15T17:00:00Z", Some("Europe/Zurich"));
		assert!(result.is_some());
		let local = result.unwrap();
		assert!(local.contains("2026-03-15"));
		assert!(local.contains("18:00"));
	}

	/// UC-002 | BR-004: Timezone Display Default
	#[test]
	fn uc002_convert_unknown_timezone_returns_none() {
		let result = convert_to_local("2026-03-15T17:00:00Z", Some("Invalid/Timezone"));
		assert!(result.is_none());
	}

	/// UC-002 | BR-004: Timezone Display Default
	#[test]
	fn uc002_convert_no_timezone_returns_none() {
		let result = convert_to_local("2026-03-15T17:00:00Z", None);
		assert!(result.is_none());
	}

	/// UC-002 | A7: UTC Output
	#[test]
	fn uc002_format_datetime_utc_returns_raw() {
		let result = format_datetime(Some("2026-03-15T17:00:00Z"), Some("Europe/Zurich"), true);
		assert_eq!(result, "2026-03-15T17:00:00Z");
	}

	/// UC-002 | BR-004: Timezone Display Default
	#[test]
	fn uc002_format_datetime_none_returns_empty() {
		let result = format_datetime(None, Some("Europe/Zurich"), false);
		assert_eq!(result, "");
	}

	/// UC-002 | BR-004: Timezone Display Default
	#[test]
	fn uc002_json_converts_every_datetime() {
		let raw = "2026-03-15T17:00:00Z";
		let appointment: AppointmentDto = serde_json::from_value(serde_json::json!({
			"timezoneId": "Europe/Zurich", "start": raw, "end": raw, "statusDeadline": raw, "remindDeadline": raw, "createdAt": raw,
			"meetingPoint": {"meetingDateTime": raw}
		}))
		.unwrap();
		let value = convert_appointment_times(&appointment).unwrap();
		for key in ["start", "end", "statusDeadline", "remindDeadline", "createdAt"] {
			assert_eq!(value[key], "Sun 2026-03-15 18:00 CET", "{key}");
		}
		assert_eq!(value["meetingPoint"]["meetingDateTime"], "Sun 2026-03-15 18:00 CET");
	}
}
