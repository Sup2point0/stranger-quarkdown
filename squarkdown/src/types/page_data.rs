use crate::config::*;
use crate::types::*;
use crate::utils;
use crate::utils::colours::*;
use crate::utils::macros::*;

use indexmap::IndexSet;
use path_clean::PathClean;
use path_macro::path;
use serde::ser::SerializeMap;
use time::Date;
use time::macros::format_description;

use std::collections::{ HashMap };
use std::path::{ Path, PathBuf };


// == IMPLEMENTATION == //

/* NOTE:
	Like in `SquarkupConfig`, for string fields we use `""` to represent the absence of a user-provided value.

	Why not `Option<String>`? Well, we're gonna check the string is non-empty before using its value anyway, so may as well collapse `None` and `Some("")` into just `""`.
*/

/// The metadata provided for an active page, parsed from its charm squark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageData
{
	/// (for internal use) Should rendering for this page be skipped?
	/// 
	/// This is set, for instance, when conflicting routes are found.
	pub(crate) _skip_render: bool,

	/// The unique stable identifier for the page, normalised from `.filepath`.
	pub shard: Shard,

	/// The location of the original `.md` file this page represents.
	pub filepath: PathBuf,
	
	/// The folder to render this page's `+page.svx` and `+page.ts` to.
	pub destination: PathBuf,
	
	/// Flags from the charm squark, excluding `live!`.
	pub flags: Strings,

	/// The short title of the page injected into `<title>`.
	pub title: String,

	/// A short description for the page injected into `<meta name="description">`.
	pub description: String,

	/// The displayed heading of the page.
	pub heading: String,

	/// A short caption for the page displayed below `.heading`.
	pub caption: String,

	/// The series(s) for which this page serves as the index page.
	pub index: IndexSet<String>,

	/// The series(s) that this page belongs to. These series should have their own pages in the site.
	pub series: IndexSet<String>,

	/// Lightweight tags to attach to the page. Unlike `.series`, these probably don’t have their own page and are only used in search filtering.
	pub tags: IndexSet<String>,

	/// When was the page first added to the repo?
	pub release_date: Option<Date>,
	pub release_date_raw: String,

	/// When was the page last edited?
	pub last_update: Option<Date>,
	pub last_update_raw: String,

	/// All the other non-native fields the user provided.
	pub other: HashMap<String, Strings>,
}

/// Query methods
impl PageData
{
	/// Is this an index page for a series?
	pub fn is_index(&self) -> bool
	{
		self.flags.contains("index")
	}
}

impl PageData
{
	/// The core charm squark fields that Squarkdown treats specially.
	pub const NATIVE_FIELDS: [&str; 16] = [
		"dest", "destination",
		"title",
		"desc", "description",
		"head", "heading",
		"capt", "caption",
		"index",
		"series",
		"tags",
		"date",   "release-date",
		"update", "last-update",
	];

	/// Turn the givern `flags` and `fields` into a fully initialised [`PageData`] object.
	pub fn init(
		filepath: PathBuf,
		flags: Strings,
		mut fields: HashMap<String, Strings>,
		config: &SquarkupConfig,
	) -> SquarkResult<Self>
	{
		let mut errs = SquarkError::multiple(slash!("parsing charm squark of {B}{}", filepath));

		let destination = {
			if let Some(raw) = fields.take_flat("destination", "dest") {
				let dest = path!(config.out.folder / utils::to_rel(&raw.replace(' ', "-"))).clean();

				if config.errors.strict && !dest.starts_with(&config.paths.root) {
					unrecoverable!(errs => {
						msg: slash!("cannot export a file to: {}", dest),
						hint: fmt!("Output files must remain under your project root when {Y}errors.strict{G} is enabled"),
						debug: vec![],
					});
				}

				dest
			}
			else if config.errors.strict {
				unrecoverable!(errs => {
					msg: fmt!("Missing field: {W}dest{R}({W}ination{R})"),
					hint: fmt!("Active pages must specify where they should be rendered to when {Y}errors.strict{G} is enabled"),
					debug: vec![
						fmt!("parsed fields: {FF}{fields:?}")
					],
				});
				PathBuf::new()
			}
			else {
				let filepath_rel = filepath.strip_prefix(&config.paths.root)
					.expect("source files are always under project root");

				let mut dest_rel = filepath_rel.with_extension("");

				if let Some(filename) = dest_rel.file_name()
					&& filename.eq_ignore_ascii_case("readme")
				{
					dest_rel = dest_rel.parent()
						.expect("source files always have a parent folder")
						.to_path_buf()
					;
				}

				path!(config.out.folder / dest_rel).clean()
			}
		};
		
		let heading     = fields.take_flat("heading", "head").unwrap_or_default();
		let title       = fields.take_flat("title", "title").unwrap_or_else(|| heading.clone());
		let caption     = fields.take_flat("caption", "capt").unwrap_or_default();
		let description = fields.take_flat("description", "desc").unwrap_or_else(|| caption.clone());

		let index  = IndexSet::from_iter(fields.take("index", "index").unwrap_or_default());
		let series = IndexSet::from_iter(fields.take("series", "series").unwrap_or_default());
		let tags   = IndexSet::from_iter(fields.take("tags", "tags").unwrap_or_default());

		let mut release_date = None;
		let mut release_date_raw = str!();

		if let Some(raw) = fields.take_flat("release_date", "date") {
			catch!(errs => {
				release_date = Some(Self::try_parse_date(&raw, "release date")?);
			});
			release_date_raw = raw;
		}

		let mut last_update = release_date;
		let mut last_update_raw = release_date_raw.clone();

		if let Some(raw) = fields.take_flat("last_update", "update") {
			catch!(errs => {
				last_update = Some(Self::try_parse_date(&raw, "last updated")?);
			});
			last_update_raw = raw;
		}

		if config.errors.strict
		{
			if !index.is_empty() && !flags.contains("index") {
				recoverable!(errs => {
					msg: fmt!("You provided {W}index{R} for a non-index page"),
					hint: fmt!("{W}index{G} is only relevant for index pages with the {W}index!{G} flag"),
					debug: vec![],
				});
			}

			if let Some(date) = release_date
			&& let Some(update) = last_update
			&& update < date
			{
				recoverable!(errs => {
					msg: fmt!("You provided a {W}last updated{R} date earlier than the {W}release date"),
					hint: str!("You can’t update a page before you release it!"),
					debug: vec![
						fmt!("last updated = {}", &last_update_raw),
						fmt!("release date = {}", &release_date_raw),
					],
				});
			}
		}

		errs.or_else(||
			Self {
				_skip_render: false,
				shard: Self::shard_for(&filepath, config),
				filepath,
				flags,
				destination,
				title, description,
				heading, caption,
				index, series, tags,
				release_date, release_date_raw,
				last_update, last_update_raw,
				other: fields,
			}
		)
	}

	/// Produce the shard for a page, normalised from `filepath`.
	#[must_use]
	pub fn shard_for(filepath: &Path, config: &SquarkupConfig) -> Shard
	{
		Shard::from(
			utils::display_rel(filepath, &config.paths.root)
		)
	}

	fn try_parse_date(date: &str, field: &str) -> SquarkResult<Date>
	{
		let date = date.replace("winter", "December");
		let date = date.replace("spring", "March");
		let date = date.replace("summer", "June");
		let date = date.replace("fall",   "September");
		let date = date.replace("autumn", "September");

		let long  = format_description!("[year] [month repr:long] [day padding:none]");
		let short = format_description!("[year] [month repr:short] [day padding:none]");

		Err(())
			.or_else(|_| Date::parse(&date, long))
			.or_else(|_| Date::parse(&date, short))
			.or_else(|_| Date::parse(&fmt!("{date} 1"), long))
			.or_else(|_| Date::parse(&fmt!("{date} 1"), short))
			.or_else(|_| Date::parse(&fmt!("{date} January 1"), long))
			.map_err(|_| SquarkError::Recoverable {
				msg: fmt!("Invalid date for {W}{field}{R}: {date}"),
				hint: fmt!("Dates use the format {W}<year> <month?> <date?>"),
				debug: vec![]
			})
	}
}

trait PageDataFieldsExt
{
	fn take(&mut self, long: &str, short: &str) -> Option<Vec<String>>;
	fn take_flat(&mut self, long: &str, short: &str) -> Option<String>;
}

impl PageDataFieldsExt for HashMap<String, Strings>
{
	/// Extract a multi-valued field from `fields`.
	fn take(&mut self, long: &str, short: &str) -> Option<Vec<String>>
	{
		self.remove(short)
			.or_else(|| self.remove(long))
			.map(|t| t.into_vec())
	}

	/// Extract a single-valued field from `fields` by joining the values with ` / `.
	fn take_flat(&mut self, long: &str, short: &str) -> Option<String>
	{
		Some(
			self.remove(short)
				.or_else(|| self.remove(long))?
				.join(" / ")
		)
	}
}


// == SERIALISATION == //

impl PageData
{
	/// Serialise to serde applying `config`.
	pub fn serialize_with_config<S>(&self, s: S, config: &SquarkupConfig) -> Result<S::Ok, S::Error>
		where S: serde::Serializer
	{
		let mut map = s.serialize_map(None)?;

		macro_rules! ser {
			($field:ident => $val:expr) => {
				map.serialize_entry(self.$field(config.out.shorter_fields), $val)
			}
		}
	
		fn format_date(date: Date) -> String {
			date
				.format(format_description!("[year]-[month]-[day]"))
				.expect("date serialisation always succeeds")
		}
		
		ser!(path => &utils::display_rel(&self.filepath, &config.paths.root))?;
		ser!(dest => &utils::display_rel(&self.destination, &config.out.folder))?;

		ser!(flags => &self.flags)?;

		if !self.title.is_empty()       { ser!(title => &self.title)? }
		if !self.description.is_empty() { ser!(desc => &self.description)? }
		if !self.heading.is_empty()     { ser!(head => &self.heading)? }
		if !self.caption.is_empty()     { ser!(capt => &self.caption)? }

		ser!(index  => &self.index)?;
		ser!(series => &self.series)?;
		ser!(tags   => &self.tags)?;
		
		if let Some(v) =  self.release_date  { ser!(date => &format_date(v))? }
		if !self.release_date_raw.is_empty() { ser!(date_raw => &self.release_date_raw)? }

		if let Some(v) =  self.last_update   { ser!(update => &format_date(v))? }
		if !self.last_update_raw.is_empty()  { ser!(update_raw => &self.last_update_raw)? }

		for (key, val) in &self.other {
			map.serialize_entry(key, val)?;
		}

		map.end()
	}

	#[must_use]
	pub fn to_serializable<'d>(&'d self, config: &'d SquarkupConfig) -> SerializablePageData<'d>
	{
		SerializablePageData { page_data: self, config }
	}
}

macro_rules! impl_field_repr
{
	($field:ident => $both:literal) => {
		impl_field_repr!($field => $both, $both);
	};
	($field:ident => $short:literal, $full:literal) =>
	{
		pub fn $field(&self, short: bool) -> &str {
			if short {$short} else {$full}
		}
	};
}

impl PageData
{
	impl_field_repr!(path       => "path",       "filepath"        );
	impl_field_repr!(dest       => "dest",       "destination"     );
	impl_field_repr!(flags      => "flags"                         );
	impl_field_repr!(title      => "title"                         );
	impl_field_repr!(desc       => "desc",       "description"     );
	impl_field_repr!(head       => "head",       "heading"         );
	impl_field_repr!(capt       => "capt",       "caption"         );
	impl_field_repr!(index      => "index"                         );
	impl_field_repr!(series     => "series"                        );
	impl_field_repr!(tags       => "tags"                          );
	impl_field_repr!(date       => "date",       "release_date"    );
	impl_field_repr!(date_raw   => "date_raw",   "release_date_raw");
	impl_field_repr!(update     => "update",     "last_update"     );
	impl_field_repr!(update_raw => "update_raw", "last_update_raw" );
	impl_field_repr!(other      => "other"                         );
}


/// A serialiser for [`PageData`].
pub struct SerializablePageData<'d>
{
	page_data: &'d PageData,
	config:    &'d SquarkupConfig,
}

impl serde::Serialize for SerializablePageData<'_>
{
	fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
		where S: serde::Serializer
	{
		self.page_data.serialize_with_config(s, self.config)
	}
}
