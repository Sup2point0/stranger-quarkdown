use super::*;
use crate::types::*;
use crate::utils;
use crate::utils::colours::*;
use crate::utils::macros::*;

use itertools::Itertools;
use tinyvec::tiny_vec;

use std::collections::{ HashMap };
use std::path::{ PathBuf };


/// A parser for the charm squark of a file.
/// 
/// This class is not publically accessible, and is only constructed inside [`parse()`](crate::parser::parse). As such it can assume that it is passed well-formed input to parse, with a _complete_ charm squark, from the opening `<!--` to the closing `-->`. The parser will terminate once it reaches the closing `-->`, so lookahead, etc. will never go out-of-bounds.
pub(super) struct CharmParser<'d>
{
	// == IMMUTABLE == //

	pub(super) config: &'d SquarkupConfig,

	/// The source file being parsed.
	pub(super) filepath: PathBuf,

	/* NOTE: Yeah, a raw `String` or `&str` would be more compact, but for how small the charm squark is anyway, it's not worth all the extra hassle */
	/// The lines of the source text to parse, containing the charm squark.
	pub(super) source_lines: Vec<Vec<char>>,

	// == MUTABLE == //

	/// The current line index: which line in [`Self::source_lines`] are we on?
	pub(super) l: usize,

	/// The current character index: which character in the current line ([`Self::source_lines`][[`l`](Self::l)]) are we on?
	pub(super) i: usize,
	
	/// Have we encountered a `<!-- #SQUARK live!` yet?
	///
	/// If so, this means the user intends for the file to be squarked up, and error checking should be stricter to catch mistakes on their end.
	pub(super) is_live: bool,

	/// Accumulated errors during parsing.
	pub(super) errors: SquarkError,

	/// Context stack of what the parser is doing, for error diagnostics.
	pub(super) ctx: ContextStack<ParseCtx>,
}

/// The public parser interface.
impl<'d> CharmParser<'d>
{
	/// Construct a parser for parsing the charm squark of `file`, using settings from `config`.
	pub fn new(source: &str, filepath: PathBuf, config: &'d SquarkupConfig) -> Self
	{
		let errors = SquarkError::multiple(fmt!(
			"parsing {B}{}",
			utils::display_rel(&filepath, &config.paths.root)
		));

		Self {
			config,
			filepath,
			source_lines: source.lines().map(|line| line.chars().collect()).collect(),
			l: 0,
			i: 0,
			is_live: false,
			errors,
			ctx: ContextStack::new(),
		}
	}
	
	/// Run the parser to completion, extracting the heading and charm squark of the source.
	pub fn parse(mut self) -> SquarkResult<PageData>
	{
		let mut page = None;

		catch!(self.errors =>
		{
			self.eat_whitespace();
			
			let mut heading = None;
			
			if self.current()? == '#' {
				heading = Some(self.parse_heading_markdown()?);
			} else if self.lookahead("<h1") {
				heading = Some(self.parse_heading_html()?);
			}

			self.eat_whitespace();

			let (flags, mut fields) = self.parse_charm_squark()?;

			if !fields.contains_key("head")
			&& !fields.contains_key("heading")
			{
				fields.insert(str!("head"), heading.into_iter().collect());
			}

			page = Some(
				PageData::init(self.filepath.clone(), flags, fields, self.config)?
			);
		});

		self.errors.depends(self.config)?;

		match page {
			Some(p) => Ok(p),
			None    => Err(SquarkError::ABANDON),
		}
	}
}

/// Parser internals specialised to Squarkdown-Flavoured Markdown.
impl CharmParser<'_>
{
	/// Parse a `# Heading` element, extracting the cleaned heading text.
	pub(super) fn parse_heading_markdown(&mut self) -> SquarkResult<String>
	{
		ctx!(self, ParseCtx::HEADING_MARKDOWN =>
		{
			self.eat("#", to!("to start heading"), to!())?;

			while self.current()? == '#' {
				self.advance()?;
			}
			self.eat_spaces();

			let heading = utils::trim_end(
				self.line()?
					.get(self.i..)
					.unwrap_or(&[])
					.iter().collect()
			);

			self.advance_line()?;
			Ok(heading)
		})
	}

	/// Parse a `<h1> Heading </h1>` element, extracting the cleaned heading text.
	pub(super) fn parse_heading_html(&mut self) -> SquarkResult<String>
	{
		ctx!(self, ParseCtx::HEADING_HTML => {
			self.eat("<h1", to!("to start HTML heading"), to!())?;

			while self.current()? != '>' {
				self.advance()?;
			}
			self.advance()?;  // consume '>'
			self.eat_whitespace();

			let mut heading = str!();

			while !self.lookahead("</h1>") {
				heading.push(self.current()?);
				self.advance()?;
				if self.i == 0 {
					self.eat_whitespace();
				}
			}
			self.eat("</h1>", to!("to end HTML heading"), to!())?;

			self.advance_line()?;
			Ok(utils::trim_end(heading))
		})
	}
	
	/// Parse the `<!-- #SQUARK live! ... -->` charm squark, extracting the flags and fields.
	pub(super) fn parse_charm_squark(&mut self) -> SquarkResult<(Strings, HashMap<String, Strings>)>
	{
		self.try_parse_squark_live()?;
		self.eat_spaces();
		let flags = self.parse_flags()?;

		if flags.contains("dead") {
			self.is_live = false;
			return Err(SquarkError::ABANDON)
		}

		self.eat_whitespace();
		let mut fields = self.parse_fields(true)?;
		
		if self.try_eat("---").is_ok() {
			let other = self.parse_fields(false)?;
			fields.extend(other);
		}

		self.eat("-->", to!("to terminate charm squark"), to!())?;

		Ok((flags, fields))
	}

	/// Attempt to look for `<!-- #SQUARK live!`.
	/// 
	/// If found, set `.is_live: true`.
	pub(super) fn try_parse_squark_live(&mut self) -> SquarkResult
	{
		self.try_eat("<!--")?;
		self.eat_whitespace();
		self.try_eat_caseless("#SQUARK")?;
		self.eat_spaces();

		self.try_eat_caseless("live!")
			.map_err(|_| 
				match self.try_eat_caseless("dead!") {
					Ok(..) => SquarkError::ABANDON,
					Err(..) => SquarkError::Recoverable {
						msg: fmt!("Expected either {W}live!{R} or {W}dead!{R} to start charm squark"),
						hint: fmt!(
							"Use {W}<!-- #SQUARK {BOLD}live!{UNBOLD}{G} for an active file, \
							\n{:8} or {W}<!-- #SQUARK {BOLD}dead!{UNBOLD}{G} if you want to mark the file as inactive",
							""
						),
						debug: self.source_printed(self.l, self.i, self.i),
					},
				}
			)?;

		self.is_live = true;
		Ok(())
	}

	/// Parse the flags in the charm squark (excluding `live!`) and return their identifiers.
	/// 
	/// ```ts
	/// <!-- #SQUARK live! feat! dev! -->
	///                    ^^^^  ^^^
	/// ```
	pub(super) fn parse_flags(&mut self) -> SquarkResult<Strings>
	{
		ctx!(self, ParseCtx::FLAGS =>
		{
			let mut flags = strings!();

			while self.current()? != '\n'
			{
				if self.lookahead("-->") { break; }

				let from = self.i;

				let ident = match self.parse_ident() {
					Ok(id) => id,
					Err(e) => {
						self.errors.push(e);
						self.advance()?;

						while let c = self.current()?
							&& !Self::is_ident_char(c)
							&& c != '\n'
						{
							self.advance()?;
						}

						continue;
					},
				};

				let c = self.current()?;

				if c == '!' {
					if let Some(allowed_flags) = &self.config.charm.flags
						&& !allowed_flags.contains(&ident)
					{
						self.errors.push(SquarkError::Recoverable {
							msg: fmt!("Unknown flag in charm squark",),
							hint:
								if allowed_flags.is_empty() {
									fmt!("Your {Y}charm.flags{G} is {W}[]{G}, so no flags except {W}live!{G} are allowed")
								} else {
									fmt!(
										"The {} you allowed in {Y}charm.flags{G} {} {W}{}",
										if allowed_flags.len() == 1 {"only flag"} else {"flags"},
										if allowed_flags.len() == 1 {"is"} else {"are"},
										allowed_flags.iter().join(&fmt!("{G} · {W}"))
									)
								},
							debug: [
								self.source_printed(self.l, from, self.i),
								self.ctx.printed(),
							].concat(),
						});
					}

					flags.push(ident);
					self.advance()?;
				}
				else {
					self.errors.push(SquarkError::Recoverable {
						msg: fmt!("Invalid flag in charm squark",),
						hint: fmt!("Flags must end in {Y}{BOLD}!{UNBOLD}{G}, like: {W}{ident}!"),
						debug: [
							self.source_printed(self.l, from, self.i),
							self.ctx.printed(),
						].concat(),
					});

					if !c.is_alphanumeric() && !c.is_whitespace() {
						self.advance()?;
					}
				}
				
				self.eat_spaces();
			}

			Ok(flags)
		})
	}

	/// Parse the fields in the charm squark and return a hashmap of the data.
	/// 
	/// # Example
	/// 
	/// ```ts
	/// <!-- #SQUARK live!
	/// | field = value
	///   ^^^^^   ^^^^^
	/// | fields = value / value / value
	///   ^^^^^^   ^^^^^   ^^^^^   ^^^^^
	/// ---
	/// | arbitrary = value
	///   ^^^^^^^^^   ^^^^^
	/// -->
	/// ```
	/// 
	/// Would give:
	/// 
	/// ```ts
	/// {
	///    field: ["value"],
	///    fields: ["value", "value", "value"],
	///    arbitrary: ["value"],
	/// }
	/// ```
	pub(super) fn parse_fields(&mut self, only_native: bool) -> SquarkResult<HashMap<String, Strings>>
	{
		ctx!(self, ParseCtx::FIELDS =>
		{
			let mut data = HashMap::new();

			self.eat_whitespace();

			while self.current()? != '-'
			{
				let (key, value) = match self.parse_field() {
					Ok(r) => r,
					Err(e) => {
						self.errors.push(e);

						let mut can_recover = true;

						loop {
							match self.current()
							{
								Ok('|') if can_recover => break,
								Ok(..) if can_recover && self.lookahead("-->") => break,
								Ok('\n') => can_recover = true,
								_        => can_recover = false,
							}
							self.advance()?;
						}
						continue;
					}
				};

				if only_native
					&& self.config.errors.strict
					&& !PageData::NATIVE_FIELDS.contains(&key.as_str())
				{
					self.errors.push(SquarkError::Recoverable {
						msg: fmt!("Invalid field {W}{key}"),
						hint: fmt!("Only Squarkdown-native fields like {W}desc{G} or {W}update{G} are allowed before {W}---"),
						debug: vec![],
					});
				}
				
				if !only_native
					&& let Some(allowed_fields) = &self.config.charm.fields
					&& !allowed_fields.contains(&key)
				{
					self.errors.push(SquarkError::Recoverable {
						msg: fmt!("Unknown field {W}{key}"),
						hint:
							if allowed_fields.is_empty() {
								fmt!("Your {Y}charm.fields{G} is {W}[]{G}, so no non-native fields are allowed")
							} else {
								fmt!(
									"The {} you allowed in {Y}charm.fields{G} {} {W}{}",
									if allowed_fields.len() == 1 {"only field"} else {"fields"},
									if allowed_fields.len() == 1 {"is"} else {"are"},
									allowed_fields.iter().join(&fmt!("{G} · {W}"))
								)
							},
						debug: [
							self.source_printed(self.l - 1, 0, usize::MAX),
							self.ctx.printed(),
						].concat(),
					});
				}

				if self.config.errors.strict && (
						value.is_empty()
					|| value.iter().all(|v| v.is_empty())
				) {
					self.errors.push(SquarkError::Warning {
						msg: fmt!("Empty field"),
						hint: fmt!("Fields cannot be empty when {Y}errors.strict{G} is enabled"),
						debug: self.source_printed(self.l - 1, 0, usize::MAX),
					});
				}

				data.insert(key, value);
				self.eat_whitespace();
			}

			Ok(data)
		})
	}

	/// Parse a single field and return its key and value.
	/// 
	/// ```ts
	/// <!-- #SQUARK live!
	/// | field1 = value
	/// | field2 = value1 / value2
	///   ^^^^^^   ^^^^^^   ^^^^^^
	/// | field3 = value1 / value2 / value3
	/// -->
	/// ```
	pub(super) fn parse_field(&mut self) -> SquarkResult<(String, Strings)>
	{
		ctx!(self, ParseCtx::FIELD =>
		{
			self.eat("|",
				to!("to start field in charm squark"),
				to!("charm squark fields look like this: {Y}| field = value")
			)?;
			self.eat_spaces();

			let key = self.parse_ident()?;
			let key = key.replace('-', "_");

			self.eat_whitespace();
			self.eat("=",
				to!("after field identifier"),
				to!("charm squark fields look like this: {Y}| field = value")
			)?;
			self.eat_whitespace();

			let values = self.parse_values()?;

			Ok((key, values))
		})
	}

	/// Parse 1 or more values in a charm squark field.
	/// 
	/// Stops when it reaches either either a `|` field separator or `-->` terminator.
	/// 
	/// ```ts
	/// <!-- #SQUARK live!
	/// | field =
	///     / value1
	///     / value2
	///       ^^^^^^
	/// | field = value
	/// -->
	/// ```
	pub(super) fn parse_values(&mut self) -> SquarkResult<Strings>
	{
		ctx!(self, ParseCtx::VALUES =>
		{
			/// All values collected so far.
			let mut values = strings!();

			/// The current value being built.
			let mut value = str!("");

			/* NOTE: Start on `true`, so leading `/ ` is ignored */
			let mut can_terminate = true;

			self.eat_whitespace();

			loop {
				let c = self.current()?;

				match c
				{
					// ` / ` flushes current value
					'/' if can_terminate && self.peek().is_some_and(char::is_whitespace) =>
					{
						let _ = self.advance();  // safe from if check
						self.eat_whitespace();

						let trimmed = utils::trim_end(std::mem::take(&mut value));
						if !trimmed.is_empty() {
							values.push(trimmed);
						}
					}

					// `|` terminates
					'|' if can_terminate => break,

					// `-->` terminates
					'-' if can_terminate && self.lookahead("--") => break,

					_ => {
						can_terminate = c.is_whitespace();
						
						if can_terminate {
							// normalise multiple whitespace into one ' '
							value.push(' ');
							self.eat_whitespace();
						} else {
							value.push(c);
							self.advance()?;
						}
					},
				}
			}
			
			if !value.is_empty() {
				values.push(utils::trim_end(value));
			}

			Ok(values)
		})
	}
}


// == TESTS == //

#[cfg(test)] use super::test_utils::*;
#[cfg(test)] use crate::config::*;
#[cfg(test)] use crate::utils::testing::*;
#[cfg(test)] use crate::utils::log;

#[cfg(test)] use assertables::*;
#[cfg(test)] use indexmap::indexset;
#[cfg(test)] use indoc::indoc;
#[cfg(test)] use path_macro::path;


#[cfg(test)]
fn parse(source: &str) -> PageData
{
	match CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG).parse() {
		Ok(page) => return page,
		Err(e) => { log::error(e); panic!("failed parse") },
	}
}


#[cfg(test)]
mod full {
	use super::*;

	use time::macros::date;

	mod empty {
		use super::*;

		#[test] fn only_live() {
			let source = indoc! {"
				# Test
				<!-- #SQUARK live! -->
			"};
			let mut config = TEST_CONFIG.clone();
			config.errors.strict = false;
			let r = CharmParser::new(source, TEST_FILE.clone(), &config).parse();
			assert_ok!( &r );
			assert_eq!( r.unwrap().heading, str!("Test") );
		}

		#[test] fn empty_fields() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest =
				| title =
				| desc =
				| head =
				| capt =
				| tags =
				-->
			"});
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes") );
			assert_eq!( page.title, "" );
			assert_eq!( page.description, "" );
			assert_eq!( page.heading, "" );
			assert_eq!( page.caption, "" );
			assert_eq!( page.tags, indexset!{} );
		}

		/// List values with `/` are correctly detected as empty.
		#[test] fn slash_empty() {
			test_exact(&[
				indoc! {"
					# Test
					<!-- #SQUARK live!
					| dest =
					| tags = /
					-->
				"},
				indoc! {"
					# Test
					<!-- #SQUARK live!
					| dest =
					| tags = / /
					-->
				"},
				indoc! {"
					# Test
					<!-- #SQUARK live!
					| dest =
					| tags =
					    /
					-->
				"},
				indoc! {"
					# Test
					<!-- #SQUARK live!
					| dest =
					| tags =
					    /
						 /
					-->
				"},
				indoc! {"
					# Test
					<!-- #SQUARK live!
					| dest =
					| tags = /
					         /
					-->
				"},
			],
			|parser, _| {
				let page = parser.parse().expect("TEST FAILED");
				assert_eq!( page.tags, indexset!{} );
			});
		}
	}

	mod short {
		use super::*;
	
		#[test] fn dest_only() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = test
				-->
			"});
			assert_eq!( page.heading, str!("Test") );
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
		}

		#[test] fn all_fields() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = test
				| title = One
				| desc = Two
				| head = Three
				| capt = Four
				| tags = five / six / seven
				| date = 2020 April 1
				| update = 2021 May 31
				-->
			"});
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
			assert_eq!( page.title, str!("One") );
			assert_eq!( page.description, str!("Two") );
			assert_eq!( page.heading, str!("Three") );
			assert_eq!( page.caption, str!("Four") );
			assert_eq!( page.tags, indexset![str!("five"), str!("six"), str!("seven")] );
			assert_eq!( page.release_date, Some(date!(2020-04-01)) );
			assert_eq!( page.last_update, Some(date!(2021-05-31)) );
		}
	}

	mod long {
		use super::*;

		#[test] fn all_fields() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| destination = test
				| title = One
				| description = Two
				| heading = Three
				| caption = Four
				| tags = five / six / seven
				| release-date = 2020 April 1
				| last-update = 2021 May 31
				-->
			"});
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
			assert_eq!( page.title, str!("One") );
			assert_eq!( page.description, str!("Two") );
			assert_eq!( page.heading, str!("Three") );
			assert_eq!( page.caption, str!("Four") );
			assert_eq!( page.tags, indexset![str!("five"), str!("six"), str!("seven")] );
			assert_eq!( page.release_date, Some(date!(2020-04-01)) );
			assert_eq!( page.last_update, Some(date!(2021-05-31)) );
		}
	}

	mod arbitrary {
		use super::*;

		#[test] fn one() {
			let page = parse(indoc! {"
				# One
				<!-- #SQUARK live!
				| dest = test
				---
				| testing = true
				-->
			"});
			assert_eq!( page.heading, str!("One") );
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
			assert_eq!( page.other["testing"], strings!("true") );
		}

		#[test] fn many() {
			let page = parse(indoc! {"
				# Many
				<!-- #SQUARK live!
				| dest = test
				---
				| one = 1
				| two = 2
				-->
			"});
			assert_eq!( page.heading, str!("Many") );
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
			assert_eq!( page.other["one"], strings!("1") );
			assert_eq!( page.other["two"], strings!("2") );
		}
	}

	mod dead {
		use super::*;

		#[test] fn only_dead() {
			let source = indoc! {"
				# Test
				<!-- #SQUARK dead!
				| dest = .
				-->
			"};
			let r = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG).parse();
			assert_matches!( r, Err(SquarkError::ABANDON) )
		}

		#[test] fn live_and_dead() {
			let source = indoc! {"
				# Test
				<!-- #SQUARK live! dead!
				| dest = .
				-->
			"};
			let r = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG).parse();
			assert_matches!( r, Err(SquarkError::ABANDON) );
		}
	}

	mod dates {
		use super::*;

		#[test] fn full() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| date = 2000 April 1
				| update = 2020 February 28
				-->
			"});
			assert_eq!( page.release_date, Some(date!(2000-04-01)) );
			assert_eq!( page.last_update, Some(date!(2020-02-28)) );
		}

		#[test] fn seasons() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| date = 2020 winter
				| update = 2021 spring
				-->
			"});
			assert_eq!( page.release_date, Some(date!(2020-12-01)) );
			assert_eq!( page.last_update, Some(date!(2021-03-01)) );
			
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| date = 2025 summer
				| update = 2025 fall
				-->
			"});
			assert_eq!( page.release_date, Some(date!(2025-06-01)) );
			assert_eq!( page.last_update, Some(date!(2025-09-01)) );
		}

		#[test] fn reject_update_before_date() {
			let source = indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| date = 2099 April 1
				| update = 2067 April 1
				-->
			"};
			let mut config = TEST_CONFIG.clone();
			config.errors.strict = true;
			config.errors.on_error = ErrorAction::KILL;
			let e = CharmParser::new(source, TEST_FILE.clone(), &config).parse().unwrap_err();
			assert_contains!( e, "before" );
		}
	}

	mod edge {
		use super::*;

		#[test] fn space_in_dest() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = a dangerous path
				-->
			"});
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/a-dangerous-path") );
		}

		#[test] fn slash_in_single() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| title = not / a / list
				| capt = not
				       / a
				       / list
				-->
			"});
			assert_eq!( page.title, str!("not / a / list") );
			assert_eq!( page.caption, str!("not / a / list") );
		}

		#[test] fn hyphen_to_underscore() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				---
				| some-field = js
				-->
			"});
			assert_eq!( page.other["some_field"], strings!("js") );
		}

		#[test] fn trailing_slash() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| tags = one /
				| desc = Works
				-->
			"});
			assert_eq!( page.tags, indexset![str!("one")] );
			assert_eq!( page.description, str!("Works") );
		}

		#[test] fn empty_arbitrary() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| desc = Works
				---
				-->
			"});
			assert_eq!( page.description, str!("Works") );
			assert_is_empty!( page.other );
		}
	}

	mod unicode {
		use super::*;

		#[test] fn carriage_returns() {
			let page = parse(indoc! {"
				# Test\r
				<!-- #SQUARK live!\r
				| dest = test\r
				-->
			"});
			assert_eq!( page.heading, str!("Test") );
			assert_eq!( page.destination, path!(*TEST_PROJECT / "src/routes/test") );
		}

		#[test] fn chinese() {
			let page = parse(indoc! {"
				# 无名之辈
				<!-- #SQUARK live!
				| dest = .
				| title = 从前有座山
				| capt = 你是我的小呀小苹果
				| tags = 一 / 二 / 三 / 四
				-->
			"});
			assert_eq!( page.heading, str!("无名之辈") );
			assert_eq!( page.title, str!("从前有座山") );
			assert_eq!( page.caption, str!("你是我的小呀小苹果") );
			assert_eq!( page.tags, indexset![str!("一"), str!("二"), str!("三"), str!("四")] );
		}
	}
}

#[cfg(test)]
mod recovery {
	use super::*;

	mod flags {
		use super::*;

		#[test] fn bad() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live! bad ignore
				| dest = .
				| title = Success
				-->
			"});
			assert_eq!( page.flags, strings![] );
			assert_eq!( page.title, str!("Success") );
		}

		#[test] fn worse() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live! very!! weird keep!
				| dest = .
				| title = Success
				-->
			"});
			assert_eq!( page.flags, strings!["very", "keep"] );
			assert_eq!( page.title, str!("Success") );
		}

		#[test] fn worst() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live! very deformed:: !confusion how! handle?
				| dest = .
				| title = Success
				-->
			"});
			assert_eq!( page.flags, strings!["how"] );
			assert_eq!( page.title, str!("Success") );
		}

		#[test] fn with_starting_hyphen() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live! -bad
				| dest = .
				| title = Success
				-->
			"});
			assert_eq!( page.title, str!("Success") );
		}

		#[test] fn unallowed() {
			let unknown = |parser: CharmParser, _: &str| {
				let e = parser.parse().unwrap_err();
				log::error(&e);
				assert_contains!( e, "Unknown flag" );
			};
			
			test_exact_for(|c| {
				c.errors.on_error = ErrorAction::KILL;
				c.charm.flags = Some(set!{});
			}, &[
				indoc! {"
					# Test
					<!-- #SQUARK live! bad!
					| dest = .
					-->
				"},
			], unknown);
			
			test_exact_for(|c| {
				c.errors.on_error = ErrorAction::KILL;
				c.charm.flags = Some(set!{str!("good")});
			}, &[
				indoc! {"
					# Test
					<!-- #SQUARK live! good! bad!
					| dest = .
					-->
				"},
			], unknown);
			
			test_exact_for(|c| {
				c.errors.on_error = ErrorAction::KILL;
				c.charm.flags = Some(set!{str!("good"), str!("fine")});
			}, &[
				indoc! {"
					# Test
					<!-- #SQUARK live! good! fine! bad!
					| dest = .
					-->
				"},
			], unknown);
		}
	}

	mod fields {
		use super::*;

		#[test] fn one() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| capt
				| desc = Works
				-->
			"});
			assert_eq!( page.caption, str!() );
			assert_eq!( page.description, str!("Works") );
		}

		#[test] fn many() {
			let page = parse(indoc! {"
				# Test
				<!-- #SQUARK live!
				| dest = .
				| date
				| capt = Still
				| update
				| desc = Works
				-->
			"});
			assert_eq!( page.release_date, None );
			assert_eq!( page.caption, str!("Still") );
			assert_eq!( page.last_update, None );
			assert_eq!( page.description, str!("Works") );
		}
	}
}

#[cfg(test)]
mod errors {
	use super::*;

	#[test] fn unexpected_end() {
		test_exact_for(|c| c.errors.on_error = ErrorAction::KILL, &[
			"# Nothing",
			"# Nothing\n",
			"\n# Nothing",
			"\n# Nothing\n",
			"# Nothing\n\n",
			"\n# Nothing\n\n",
			"\n\n# Nothing\n\n",
			indoc! {"
				# Heading
				<!--
			"},
			indoc! {"
				# Heading
				<!-- #SQUARK live!
			"},
			indoc! {"
				# Heading
				<!-- #SQUARK live!
				| dest = .
			"},
		],
		|parser, _| {
			let e = parser.parse().unwrap_err();
			log::error(&e);
			assert_contains!( &e, "Unexpected end of file" );
		});
	}

	#[test] fn missing_live_or_dead() {
		test_exact_for(|c| c.errors.on_error = ErrorAction::KILL, &[
			indoc! {"
				# Heading
				<!-- #SQUARK
			"},
			indoc! {"
				# Heading
				<!-- #SQUARK

			"},
		],
		|parser, _| {
			let e = parser.parse().unwrap_err();
			log::error(&e);
			assert_contains!( &e, "to start charm squark" );
		});
	}

	#[test] fn invalid_fields() {
		test_exact_for(|c| {
			c.errors.on_error = ErrorAction::KILL;
			c.charm.fields = Some(set!{});
		}, &[
			indoc! {"
				# Heading
				<!-- #SQUARK live!
				| dest = .
				---
				| hmm = ?
				-->
			"},
		],
		|parser, _| {
			let e = parser.parse().unwrap_err();
			log::error(&e);
			assert_contains!( e, "no non-native fields are allowed");
		});
	}
}

#[cfg(test)]
mod partial {
	use super::*;

	mod parse_heading_markdown {
		use super::*;

		#[test] fn matches_single_line() {
			test_expected(&[
				("# ",            ""),
				("# Sup",         "Sup"),
				("# Suppety Sup", "Suppety Sup"),
			],
			|mut parser, expected| {
				let r = parser.parse_heading_markdown();
				assert_ok!( &r );
				assert_eq!( r.unwrap(), str!(*expected) );
			});
		}

		#[test] fn matches_multi_line() {
			test_expected(&[
				("# \nDECOY",            ""),
				("# Sup\nDECOY",         "Sup"),
				("# Suppety Sup\nDECOY", "Suppety Sup"),
			],
			|mut parser, expected| {
				let r = parser.parse_heading_markdown();
				assert_ok!( &r );
				assert_eq!( r.unwrap(), str!(*expected) );
			});
		}

		#[test] fn fails() {
			test_exact(&[
				" ",
				"Sup",
				"Don't Do It",
			],
			|mut parser, _case| {
				let e = parser.parse_heading_markdown().unwrap_err();
				assert_contains!( e, "start heading" );
			});
		}
	}

	mod parse_heading_html {
		use super::*;

		#[test] fn matches_single_line() {
			test_expected(&[
				("<h1></h1>",              ""),
				("<h1> </h1>",             ""),
				("<h1>Sup</h1>",           "Sup"),
				("<h1>Sup </h1>",          "Sup"),
				("<h1> Sup</h1>",          "Sup"),
				("<h1> Sup </h1>",         "Sup"),
				("<h1>Suppety Sup</h1>",   "Suppety Sup"),
				("<h1>Suppety Sup </h1>",  "Suppety Sup"),
				("<h1> Suppety Sup</h1>",  "Suppety Sup"),
				("<h1> Suppety Sup </h1>", "Suppety Sup"),
			],
			|mut parser, expected| {
				let r = parser.parse_heading_html();
				assert_ok!( &r );
				assert_eq!( r.unwrap(), str!(*expected) );
			});
		}

		#[test] fn matches_with_attributes() {
			test_expected(&[
				("<h1 align=\"center\"></h1>",              ""),
				("<h1 align=\"center\"> </h1>",             ""),
				("<h1 align=\"center\">Sup</h1>",           "Sup"),
				("<h1 align=\"center\">Sup </h1>",          "Sup"),
				("<h1 align=\"center\"> Sup</h1>",          "Sup"),
				("<h1 align=\"center\"> Sup </h1>",         "Sup"),
				("<h1 align=\"center\">Suppety Sup</h1>",   "Suppety Sup"),
				("<h1 align=\"center\">Suppety Sup </h1>",  "Suppety Sup"),
				("<h1 align=\"center\"> Suppety Sup</h1>",  "Suppety Sup"),
				("<h1 align=\"center\"> Suppety Sup </h1>", "Suppety Sup"),
			],
			|mut parser, expected| {
				let r = parser.parse_heading_html();
				assert_ok!( &r );
				assert_eq!( r.unwrap(), str!(*expected) );
			});
		}

		#[test] fn matches_multi_line() {
			test_expected(&[
				(
					indoc! {"
						<h1>
							Sup
						</h1>
					"},
					"Sup"
				),
				(
					indoc! {"
						<h1>
							Suppety Sup
						</h1>
					"},
					"Suppety Sup"
				),
				(
					indoc! {"
						<h1>
							Suppety
							Sup
						</h1>
					"},
					"Suppety\nSup"
				),
			],
			|mut parser, expected| {
				let r = parser.parse_heading_html();
				assert_ok!( &r );
				assert_eq!( r.unwrap(), str!(*expected) );
			});
		}
	}

	mod parse_charm_squark {
		use super::*;
		
		#[test] fn no_fields() {
			let source = "<!-- #SQUARK live! -->";
			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);

			let (flags, fields) = parser.parse_charm_squark().unwrap();
			assert_eq!( flags, strings!() );
			assert_eq!( fields, HashMap::new() );
		}

		#[test] fn one_field() {
			let source = indoc! {"
				<!-- #SQUARK live!
				| dest = test
				-->
			"};

			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
			let (flags, fields) = parser.parse_charm_squark().unwrap();

			assert_eq!( flags, strings![] );

			assert_eq!( fields, HashMap::from([
				(str!("dest"), strings!["test"]),
			]));
		}

		#[test] fn one_field_many_flags() {
			let source = indoc! {"
				<!-- #SQUARK live! feat! dev!
				| dest = test
				-->
			"};

			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
			let (flags, fields) = parser.parse_charm_squark().unwrap();

			assert_eq!( flags, strings!["feat", "dev"] );

			assert_eq!( fields, HashMap::from([
				(str!("dest"), strings!["test"]),
			]));
		}

		#[test] fn many_fields() {
			let source = indoc! {"
				<!-- #SQUARK live!
				| dest = test
				| head = tests
				| title = testing
				-->
			"};

			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
			let (flags, fields) = parser.parse_charm_squark().unwrap();

			assert_eq!( flags, strings![] );
			
			assert_eq!( fields, HashMap::from([
				(str!("dest"), strings!["test"]),
				(str!("head"), strings!["tests"]),
				(str!("title"), strings!["testing"]),
			]));
		}

		#[test] fn many_fields_values() {
			let source = indoc! {"
				<!-- #SQUARK live!
				| dest = test
				| tags = prot / deut / trit
				-->
			"};

			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
			let (flags, fields) = parser.parse_charm_squark().unwrap();

			assert_eq!( flags, strings![] );
			
			assert_eq!( fields, HashMap::from([
				(str!("dest"), strings!["test"]),
				(str!("tags"), strings!["prot", "deut", "trit"]),
			]));
		}

		#[test] fn many_flags_fields_values() {
			let source = indoc! {"
				<!-- #SQUARK live! feat! dev!
				| dest = test
				| tags = prot / deut / trit
				-->
			"};

			let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
			let (flags, fields) = parser.parse_charm_squark().unwrap();

			assert_eq!( flags, strings!["feat", "dev"] );
			
			assert_eq!( fields, HashMap::from([
				(str!("dest"), strings!["test"]),
				(str!("tags"), strings!["prot", "deut", "trit"]),
			]));
		}
	}

	mod parse_flags {
		use super::*;

		#[test] fn matches() {
			test_expected(&[
				("live!", vec![str!("live")]),
				("one!two!", vec![str!("one"), str!("two")]),
				("one! two!", vec![str!("one"), str!("two")]),
				("kebab-case! snake_case!", vec![str!("kebab-case"), str!("snake_case")]),
			],
			|mut parser, expected_flags| {
				let flags = parser.parse_flags().unwrap();
				assert_eq!( flags.as_slice(), expected_flags );
			});
		}
		
		#[test] fn ignores() {
			test_expected(&[
				("live! ignore\n",     vec!["live"]),
				("live!\nignore\n",    vec!["live"]),
				("live! \nignore\n",   vec!["live"]),
				("live!\n ignore\n",   vec!["live"]),
				("one! ignore two!\n", vec!["one", "two"]),
				(
					"kebab-case! ignore-me snake_case! ignore_me\n",
					vec!["kebab-case", "snake_case"]
				),
			],
			|mut parser, expected_flags| {
				let flags = parser.parse_flags().unwrap();
				assert_eq!( flags.as_slice(), expected_flags );
			});
		}

		#[test] fn recovers() {
			test_expected(&[
				("live!ignore:ignored", "must end in"),
			],
			|mut parser, expected_err| {
				parser.parse_flags().unwrap();
				assert_contains!( parser.errors, expected_err );
			});
		}
	}

	#[test] fn parse_fields_usual()
	{
		let source = indoc! {"
			| field = value
			| fields = one / two / three
			-->
		"};

		let mut parser = CharmParser::new(source, TEST_FILE.clone(), &TEST_CONFIG);
		let fields = parser.parse_fields(false).unwrap();

		assert!( fields.contains_key("field") );
		let field = &mut fields["field"].iter();
		assert_eq!( field.next(), Some(&str!("value")) );
		assert_eq!( field.next(), None );

		assert!( fields.contains_key("fields") );
		let field = &mut fields["fields"].iter();
		assert_eq!( field.next(), Some(&str!("one")) );
		assert_eq!( field.next(), Some(&str!("two")) );
		assert_eq!( field.next(), Some(&str!("three")) );
		assert_eq!( field.next(), None );
	}

	#[test] fn parse_field()
	{
		test_expected(&[
			("| field = value\n-->",       ("field", vec!["value"])),
			("| field = one / two\n-->",   ("field", vec!["one", "two"])),
			("| field = / one / two\n-->", ("field", vec!["one", "two"])),
		],
		|mut parser, (key, targets)| {
			let (field, values) = parser.parse_field().unwrap();
			assert_eq!( field, *key );
			assert_eq!( values.as_slice(), targets );
		});
	}

	mod parse_values {
		use super::*;

		#[test] fn one_usual() {
			test_exact(&[
				"success\n| field = value",
				"success\n-->",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("success")) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn many_usual() {
			test_exact(&[
				"one / two / three\n| field = value",
				"one / two / three\n-->",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("one")) );
				assert_eq!( values.next(), Some(str!("two")) );
				assert_eq!( values.next(), Some(str!("three")) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn one_multi_line() {
			test_exact(&[
				"suc\ncess |",
				"suc\n cess |",
				"suc \ncess |",
				"suc \n cess |",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("suc cess")) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn many_multi_line() {
			test_exact(&[
				"one\n / two\n / three |",
				"one\n/ two\n/ three |",
				"one / \ntwo / \nthree |",
				"one /\ntwo /\nthree |",
				"one\n / \ntwo\n / \nthree |",
				"one\n/\ntwo\n/\nthree |",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("one")) );
				assert_eq!( values.next(), Some(str!("two")) );
				assert_eq!( values.next(), Some(str!("three")) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn one_weird() {
			test_exact(&[
				"success\n  | field = value",
				"success \n| field = value",
				"success \n  | field = value",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("success")) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn one_bad() {
			test_expected(&[
				("not/good |", "not/good"),
				("not /good |", "not /good"),
				("not/ good |", "not/ good"),
			],
			|mut parser, expected| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!(*expected)) );
				assert_eq!( values.next(), None );
			});
		}

		#[test] fn many_weird() {
			test_exact(&[
				"one / two |",
				"one / / two |",
				"one / /\n/ two |",
			],
			|mut parser, _case| {
				let mut values = parser.parse_values().unwrap().into_iter();
				assert_eq!( values.next(), Some(str!("one")) );
				assert_eq!( values.next(), Some(str!("two")) );
				assert_eq!( values.next(), None );
			});
		}
	}
}
