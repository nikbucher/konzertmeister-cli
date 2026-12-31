use crate::model::Reply;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "km", version, about = "Konzertmeister CLI — manage appointments for music associations")]
pub struct Cli {
	#[command(subcommand)]
	pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
	/// Manage association profiles
	Config {
		#[command(subcommand)]
		action: ConfigAction,
	},
	/// Manage appointments
	Appointment {
		#[command(subcommand)]
		action: AppointmentAction,
	},
	/// Manage members
	Member {
		#[command(subcommand)]
		action: MemberAction,
	},
	/// View appointment replies
	Reply {
		#[command(subcommand)]
		action: ReplyAction,
	},
	/// View recorded attendance
	Attendance {
		#[command(subcommand)]
		action: AttendanceAction,
	},
	/// Print a shell completion script
	Completions {
		/// Target shell
		#[arg(value_enum)]
		shell: clap_complete::Shell,
	},
}

#[derive(Subcommand)]
pub enum ConfigAction {
	/// Create or update an association profile
	Set {
		/// Profile name
		name: String,
		/// API key (omit to be prompted)
		#[arg(long)]
		api_key: Option<String>,
		/// Creator email (omit to be prompted)
		#[arg(long)]
		creator_mail: Option<String>,
	},
	/// Set the default profile
	Default {
		/// Profile name to set as default
		name: String,
	},
	/// Open config file in $EDITOR
	Edit,
	/// Print the config file path
	Path,
}

#[derive(clap::Args)]
pub struct ListArgs {
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,

	/// Filter start date (ISO 8601, e.g. 2026-01-01)
	#[arg(long)]
	pub from: Option<String>,

	/// Filter end date (ISO 8601, e.g. 2026-12-31)
	#[arg(long)]
	pub to: Option<String>,

	/// Filter by appointment type ID (repeatable)
	#[arg(long = "type", action = clap::ArgAction::Append)]
	pub type_ids: Vec<i32>,

	/// Show only active appointments
	#[arg(long)]
	pub active: bool,

	/// Show only cancelled appointments
	#[arg(long)]
	pub cancelled: bool,

	/// Show only published appointments
	#[arg(long, conflicts_with = "unpublished")]
	pub published: bool,

	/// Show only unpublished appointments
	#[arg(long)]
	pub unpublished: bool,

	/// Sort mode
	#[arg(long, value_enum)]
	pub sort: Option<SortMode>,

	/// Output format
	#[arg(long, value_enum, default_value = "json")]
	pub format: OutputFormat,

	/// Display times in UTC instead of local timezone
	#[arg(long)]
	pub utc: bool,

	/// Fetch only this page (disables auto-pagination)
	#[arg(long)]
	pub page: Option<i32>,

	/// Filter by tag (repeatable)
	#[arg(long, action = clap::ArgAction::Append)]
	pub tag: Vec<String>,
}

#[derive(clap::Args)]
pub struct CreateArgs {
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,

	/// Appointment template external ID (from Konzertmeister web UI)
	#[arg(long)]
	pub template: String,

	/// Start datetime (naive → local TZ, or provide offset/Z for explicit TZ)
	#[arg(long)]
	pub start: String,

	/// Override the appointment name from the template
	#[arg(long)]
	pub name: Option<String>,

	/// Override the appointment description from the template
	#[arg(long)]
	pub description: Option<String>,

	/// Show the request payload without sending it
	#[arg(long)]
	pub dry_run: bool,
}

#[derive(ValueEnum, Clone)]
pub enum SortMode {
	Startdate,
	Deadline,
}

#[derive(ValueEnum, Clone, Debug, PartialEq)]
pub enum OutputFormat {
	Json,
	Table,
}

#[derive(Subcommand)]
pub enum AppointmentAction {
	/// List appointments with optional filters
	List(ListArgs),
	/// Create an appointment from a template
	Create(CreateArgs),
}

#[derive(Subcommand)]
pub enum MemberAction {
	/// List association members
	List(MemberListArgs),
	/// Add a person to the association
	Add(MemberWriteArgs),
	/// Change an existing member's details or data fields
	Update(MemberWriteArgs),
}

#[derive(Subcommand)]
pub enum ReplyAction {
	/// List replies to an appointment
	List(ReplyListArgs),
}

#[derive(Subcommand)]
pub enum AttendanceAction {
	/// List recorded attendance for an appointment
	List(AttendanceListArgs),
}

#[derive(clap::Args)]
pub struct MemberListArgs {
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,
	/// Show only the member with this email address (case insensitive)
	#[arg(long)]
	pub mail: Option<String>,
	/// Output format
	#[arg(long, value_enum, default_value = "json")]
	pub format: OutputFormat,
}

#[derive(clap::Args)]
pub struct MemberWriteArgs {
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,
	/// Email address identifying the member
	#[arg(long)]
	pub mail: String,
	/// First name (editable for accounts that have not signed up)
	#[arg(long)]
	pub firstname: Option<String>,
	/// Last name (editable for accounts that have not signed up)
	#[arg(long)]
	pub lastname: Option<String>,
	/// Mobile phone number
	#[arg(long)]
	pub mobile_phone: Option<String>,
	/// String data field, e.g. --prop-string section=brass (repeatable)
	#[arg(long = "prop-string", value_name = "EXT=VALUE", value_parser = parse_property, action = clap::ArgAction::Append)]
	pub prop_string: Vec<(String, String)>,
	/// Number data field, e.g. --prop-number score=1.5 (repeatable)
	#[arg(long = "prop-number", value_name = "EXT=VALUE", value_parser = parse_property, action = clap::ArgAction::Append)]
	pub prop_number: Vec<(String, String)>,
	/// Date and time data field, e.g. --prop-date joined=2026-06-15T19:30:00+02:00 (repeatable)
	#[arg(long = "prop-date", value_name = "EXT=VALUE", value_parser = parse_property, action = clap::ArgAction::Append)]
	pub prop_date: Vec<(String, String)>,
	/// Boolean data field, e.g. --prop-bool active=true (repeatable)
	#[arg(long = "prop-bool", value_name = "EXT=VALUE", value_parser = parse_property, action = clap::ArgAction::Append)]
	pub prop_bool: Vec<(String, String)>,
	/// Show the request as JSON without sending it
	#[arg(long)]
	pub dry_run: bool,
}

fn parse_property(value: &str) -> Result<(String, String), String> {
	let (key, val) = value.split_once('=').ok_or("Expected EXT=VALUE")?;
	if key.is_empty() {
		return Err("Property external ID must not be empty".into());
	}
	Ok((key.to_string(), val.to_string()))
}

#[derive(clap::Args)]
pub struct ReplyListArgs {
	/// Appointment ID from appointment list
	#[arg(value_name = "APPOINTMENT_ID")]
	pub app_id: i64,
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,
	/// Show only replies with this value
	#[arg(long, value_enum)]
	pub reply: Option<Reply>,
	/// Output format
	#[arg(long, value_enum, default_value = "json")]
	pub format: OutputFormat,
}

#[derive(clap::Args)]
pub struct AttendanceListArgs {
	/// Appointment ID from appointment list
	#[arg(value_name = "APPOINTMENT_ID")]
	pub app_id: i64,
	/// Association profile to use (overrides default)
	#[arg(long)]
	pub association: Option<String>,
	/// Show only members recorded as present
	#[arg(long, conflicts_with = "absent")]
	pub attending: bool,
	/// Show only members recorded as absent
	#[arg(long, conflicts_with = "attending")]
	pub absent: bool,
	/// Output format
	#[arg(long, value_enum, default_value = "json")]
	pub format: OutputFormat,
}
