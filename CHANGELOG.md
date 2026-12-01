# Squarkdown Changelog


<br>


## Versioning Policy

Squarkdown does not use semantic versioning. (sorry :P)

Instead, we use the versioning system you’ll find in most games. For version `4.major.minor`:

- Increments to `minor` bring bug fixes, improvements and optimisations.
- Increments to `major` bring significant new features and *possibly* breaking changes.

Since Squarkdown is a build tool rather than a framework, and primarily made for myself, backwards compatibility is a *nice-to-have*, but not a critical concern. I try to avoid breaking changes when I can, but I won’t hesitate to make them if it makes sense for the tool.

Sometimes you may find things breaking (usually by erroring) with `minor` updates, because Squarkdown has become *stricter* with its checks or error handling.


<br>


## Known Issues

I’m working on fixing these!

- Markdown inside `#SQUARK only` is not properly parsed, meaning links are not rewritten.
- `<!-- #SQUARK squark? --> usage <!-- #SQUARK squark. -->` in one line is not parsed and applied correctly.


<br>


## v4.10.3

### New
- Skip rendering for pages with conflicting destinations when `errors.strict` is enabled.

### Fixes
- Parser no longer hanging when you start a charm squark flag with `-`.


## v4.10.2

### New
- `squarkdown --assets` ignores `.git/` and `node_modules/` when searching for assets.
  - These shouldn’t be in your assets directory anyway, but this’ll help avoid your files blowing up if you run `--assets` with `assets.folder` missing or misconfigured =)
- Error if `| index =` is set for a page without an `index!` flag.

### Fixes
- Fix long-standing unnoticed bug where if `link-broken` or `link-inactive` are set to `link-to-github`, the rewritten link is to the current file, not the actual linked file. Oops!


## v4.10.1

### Fixes
- Export `index` and `series` fields when rendering `+page.ts`.


## v4.10

### New
- `| series =` field for specifying which series(s) a page should be grouped under.
  - For instance, use `| series = docs` to categorise a page with other documentation pages.
  - See [FAQ § Difference between `series` and `tags`](docs/faq.md#whats-the-difference-between-series-and-tags) to understand where you’d want `series` vs `tags`.
- `index!` flag for marking pages as the index page for its series.
- `| index =` field for specifying which series a page is the index page for.
  - If not provided, Squarkdown will fallback to `series`, so the page becomes the index page for the series(s) it is part of.
- Count `links` and `dead_links` in exported site data.

### Fixes
- `format.inject-head` was not being respected.


<br>


## v4.9.2

### Fixes
- `format.escape-angles` and `.escape-braces` were not being read from your config!


## v4.9.1

### Fixes
- Preserve original text when repairing `</table>`, instead of replacing it with just `</table>`.


## v4.9

### New
- `format.escape-angles` option, enabled by default.
  - This replaces `<>` outside of HTML tags with `&lt;` `&gt;` for HTML safety.
- `format.escape-braces` option, enabled by default.
  - This replaces `{}` outside of code with `&lbrace;` `&rbrace;` for Svelte safety.
- `squarkdown clean --assets` to delete asset files.
- `squarkdown --compact` flag to collapse error messages.

### Fixes
- Escape `"` inside `<meta name="description">` as `&quot;` instead of `\"` (which doesn’t escape properly).
- Truncate previous and next lines of source snapshots in rendering errors.


<br>


## v4.8.2

### Fixes
- Insert missing `<tr>` too when `format.repair-tables = true`, and fix other edge cases.


## v4.8.1

### New
- Support HTML `<h1> Page Heading </h1>`, not just Markdown `# Page Heading`.
- Warn if a charm squark field has no value when `errors.strict = true`:

  ```hs
  ▲ Empty field
  │  
  │      4 │  | capt =
  │      5 │  | tags = /
  │      6 │  -->
  │  
  = hint: Fields cannot be empty when errors.strict is enabled
  ```

### Fixes
- Repair `<table>` when next element is `<th>` or `<td>`.
- Avoid overflow on addition when printing parsing errors.


## v4.8

### Breaking
- `format.externalise-links` now defaults to `true` instead of `false`.

### New
- Rewrite absolute links!
  - These are resolved against your project root.
  - Note that if your squarkup config is not in your project root, this means you may run into issues.
- `[charm]` config category for customising the charm squark:
  - `charm.flags` to set allowed flags.
  - `charm.fields` to set allowed additional fields.
  - Squarkdown will error if a non-whitelisted flag or field is present in a page’s charm squark.
- `assets.base-path` option.
  - This is prepended to asset links, in case your assets are not served from root (like on `github.io` sites).
- `format.repair-tables` option.
  - This inserts missing `<tbody>` into `<table>` elements when rendering.
- `squarkdown --no-warn` to hide warnings.

### Fixes
- Deduplicate tags in charm squark. (Order is still preserved)
- Deduplicate pages in `tags` arrays in `site.json`.
- Fix a parser error that should be recoverable rather than irrecoverable.


<br>


## v4.7.1

### Fixes
- Fix out-of-bounds index when printing parsing errors.
- Fix highlighting in parser errors.


## v4.7

### New
- The squarkup config schema has been stabilised.
  - You can use this for error-checking, autocomplete and hover tooltips in your IDE!

  ```toml
  #:schema https://sup2point0.github.io/stranger-quarkdown/schemas/latest.json
  ```

  - See [the site](https://sup2point0.github.io/stranger-quarkdown/schemas) for more.
- Truncate source snapshots so that they don’t overflow the terminal.

### Fixes
- Repair error printing.
- Warnings no longer fail squarkup when `errors.on-error = "kill"`.

### Changes
- Improve console output.
- Error messages during rendering are now printed eagerly instead of aggregated and grouped at the end.
  - This means messier output, but reduced memory usage :P
  - Tip: you can remedy the issue by passing `--quiet` to hide all the debug info.
- Restructure internal pipeline for better error propagation with lower memory usage.


<br>


## v4.6.1

### Fixes
- Rewrite dead links to `href="?"` instead of `href=""` when `errors.link-broken = "mark-broken"` or `errors.link-inactive = "mark-broken"`.
- Do not try resolving empty links.


## v4.6

### New
- `errors.link-broken` option (returns)
  - This is distinct to the existing `errors.link-inactive`.
  - `link-broken` determines how links to *nonexistent* files should be handled.
  - The values for `link-broken` are the same as `link-inactive` (`error`, `mark-broken`, `strip-extension`, `link-to-github`).
- Parser error messages now include source snapshots too!

  ```hs
  ─────────────────────────────
  × 1 error while parsing example.md
  ─────────────────────────────
  × expected an identifier, but found !
  │  
  │      1 │  # Hmm, this charm squark looks suspicious
  │      2 │  <!-- #SQUARK live! very!! weird flags!
  │        │                         ^^
  │      3 │  | dest = .
  │  
  │ while parsing identifier
  │ while parsing flags
  = hint: identifiers must start with an alphanumeric character or _.~
  ─────────────────────────────
  ```

  - Unlike renderer errors, these are much cheaper to compute, so you don’t need `errors.debug = true` to have them.
- `squarkdown clean --dry-run`, so that you can also check which files Squarkdown would delete.

### Fixes
- Improve charm squark parsing:
  - Better recovery from errors
  - Better reliability with fewer opportunities for panics


<br>


## v4.5.2

### Fixes
- `format.inject-head` was not being read from `squarkup.toml`.


## v4.5.1

### New
- Indent error messages to make scanning them easier ;)

### Fixes
- Fix issues with excessive lines in error output.
- Fix inconsistent error message highlighting.


## v4.5

### New
- Links to folders are now resolved, not just links to `.md` files!

  ```md
  Before we’d rewrite [this file link](file.md), but now we also rewrite [this folder link](folder/).
  ```

  - Squarkdown will look for the `README.md` file in that folder and use that page’s `.destination`.

- `format.externalise-links` now works.
  - It is disabled by default, so opt in with `format.externalise-links = true`.
  - This will rewrite links containing `<sup>↗</sup>` into `<a target="_blank">` links, e.g.

  ```md
  <!-- before -->
  [GitHub<sup>↗</sup>](https://github.com/Sup2point0)

  <!-- after -->
  <a target="_blank" href="https://github.com/Sup2point0">GitHub<sup>↗</sup></a>
  ```

- `squarkdown --quiet` option to hide info output.


<br>


## v4.4.1

### Fixes
- Internal optimisations


## v4.4

### New
- `squarkdown init` to set up Squarkdown in a project!
- `squarkdown --dry-run` to run Squarkdown without producing side effects!
- Accept `squarkdown help` alongside `squarkdown --help`.

### Fixes
- Highlighting improvements
- Internal optimisations


<br>


## v4.3.3

### New
- Check `paths.sources` directories do not contain dangerous `..` traversal.

### Fixes
- Fix render count when `errors.on-error = "warn"`.
- Improve rendering reliability of inline `<!-- comment -->`s.


## v4.3.2

### Fixes
- Fix rendering issues when using an image inside a link, i.e. `[![img](img)](link)`.


## v4.3.1

### Fixes
- Properly sanitise `[]` inside links when rendering.
  - `[[link]](link)` now gets safely rewritten to `[&lbrace;link&rbrace;](link)` (instead of `[\[link]](link)`, which was broken).
- Change more panics to errors in renderer.


## v4.3

### Breaking
Changes to `errors.link-broken`:

- Rename `errors.link-broken` to `.link-inactive` to better reflect its purpose.
  - It only handles links to existing files that *would* break in the site.
  - It does not handle *already* broken links to nonexistent `.md` files.
- Rename `mark-invalid` option to `mark-broken`.
  - The attached class is `broken-link`.
- Default `errors.link-inactive = "error"` (was `strip-extension`).
  - Stripping extension is rarely what you want; erroring is a much saner default.
- Remove `--no-parallel` CLI option.

### New
- `mark-broken`, `strip-extension`, `link-to-github` options for `errors.link-inactive` now work.
- `squarkdown clean` command to delete Squarkdown’s rendered output!
  - This command comes with safety checks to only delete files not in Git.
- Add a timestamp to rendered `+page.ts` files.


<br>


## v4.2.3

### New
- Error when a page has an unclosed charm squark when `errors.strict = true`:

  ```md
  # This charm squark
  <!-- #SQUARK live!
  | destination = unclosed-charm-squark
  
  This page’s charm squark was not closed
  ```

### Fixes
- Fix critical issues with `#SQUARK slash` not removing all Markdown content.
- Fix issues with `#SQUARK slash` and `#SQUARK leave` interacting.


## v4.2.2

### New
- Check for unknown categories and options in squarkup config.
  - If you accidentally mistype a category, it’ll no longer be silently ignored (which could be very annoying to pin down!)

### Fixes
- Preserve `&ensp;` and `&emsp;` HTML entities.


## v4.2.1

### Fixes
- Extend `PageData<>` in `+page.ts` with your non-native fields:

  ```ts
  type OtherFields =
    | "your_field"
    | "your_other_field"
  ;

  export function load(): PageData<"long"> & Record<OtherFields, string[]> {
    ...
  }
  ```

- Strip colours from `squarkdown --version` for compatibility with other standard command-line tools.


## v4.2.0

### New
New squarkup config options:

- `project` options:
  - `project.name`: The displayed name of your project.
  - `project.github`: The GitHub name of your project.

- `format.inject-head` to inject `<head>` metadata into rendered pages (enabled by default):

  ```md
  <svelte:head>
    <title> Some Page · My Project </title>
    <meta name="description" content="Never gonna give you up" />
  </svelte:head>
  ```

  - `My Project` is replaced with `project.name`.

- `errors.debug` to enable more helpful debug output
  - When enabled, error messages will show a snapshot of where in the source text they were encountered!

  ```hs
  ─────────────────────────────
  × 1 error while rendering example.md
  ─────────────────────────────
  × unknown twin squark: unknown
  │  
  │      6 │  Hmmm, this squark looks suspicious
  │      7 │  <!-- #SQUARK unknown? -->
  │      8 │  Squarkdown will ignore it.
  │  
  = hint: valid twin squarks are leave · slash · only
  ─────────────────────────────
  ```


<br>


## v4.1.5

### Fixes
- Fix slight issues with line breaks in render output.


## v4.1.4

### Fixes
- Fix issues with `#SQUARK leave` interacting with `#SQUARK only`.


## v4.1.3

### Fixes
- Fix issue with squarks being processed inside code contexts.
- Remove stray debug output that snuck into production...


## v4.1.2

### Fixes
- Properly handle `<!-- #SQUARK only? ... #SQUARK only. -->`.
- Improve Markdown rendering to cover more edge cases involving `<!-- comments -->`.


## v4.1.1

### Changes
- Use SIMD when parsing Markdown (on x86-64), which should mean speedups in performance!

### Fixes
- Include `.shard` when rendering `+page.ts`.
- Correct `.filepath` -> `.path` in `PageData<"short">`.


## v4.1.0

### Breaking
- Flatten arbitrary fields in `+page.ts` (like in `site.json`).
  - Before:

  ```ts
  return {
    filepath: "readme.md",
    ...,
    other: {
      some_arbitrary_field: true,
      random_message: ["sup", "world"],
    },
  };
  ```

  - Now:

  ```ts
  return {
    filepath: "readme.md",
    ...,
    "some_arbitrary_field": true,
    "random_message": ["sup", "world"],
  };
  ```

  - Arbitrary fields are also now surrounded with `""` for safety.

### New
- Render pages in parallel!
  - Pass `--no-parallel` to disable parallelism (internal feature, likely to be removed in future).
- Infer a page’s destination if not provided when `errors.strict = false`.
  - This means the bare minimum for a file to be squarked up is now just `<!-- #SQUARK live! -->` with nothing more:

  ```md
  # Page
  <!-- #SQUARK live! -->
  ```

  - If this page were under `/docs/page.md`, its destination would inferred to be `/site/src/routes/docs/page/`.
  - However, for safety it’s still best to always explicitly state the destination, so `errors.strict` must be disabled to opt-in to this.


<br>


## v4.0.5

### Fixes
- Fix issues with maths rendering (e.g. `$[1, 2]$` being rendered to `$\[1, 2\]$`).
- `import type { PageData } from` `"stranger-quarkdown"` instead of `"squarkdown"`.

### Changes
- Site data uses sorted `BTreeMap` instead of `HashMap`, so keys are now sorted alphabetically.


## v4.0.4

### New
- Check `out.site-data-path` is under your project root when `errors.strict = true`.

### Fixes
- Fix resolution of links with both `%20` and a `#section` anchor (e.g. `other%20file#introduction`).


## v4.0.3

### New
- Site data now respects `out.shorter-fields = true`.


## v4.0.2

### New
- `squarkdown --version` command

### Fixes
- Improve command arguments parsing to be more robust.


## v4.0.1

### New
- Validate `| field =` that appear before `---` are strictly Squarkdown-native fields:

  ```md
  # Page
  <!-- #SQUARK live!
  | dest = page
  | date = 2026 October 6
  | unknown = not allowed!
  ---
  | arbitrary = allowed
  -->
  ```

  - Opt in with `errors.strict = true`.

### Fixes
- Fix `release-date` and `last-update` long-form fields.
- Correctly override `# Heading` when `| heading =` is set.
  - Before, this would result in the page having `heading: "Upper"`:

    ```md
    # Upper
    <!-- #SQUARK live!
    | heading = Lower
    -->
    ```

  - Now it is correctly overridden to `"Lower"`.
  - (This only applied for the long-form `heading`, not the shorthand `head`.)


<br>


## v4.0

Squarkdown has been rewritten in Rust. Yeah, I’m sorry, lmao.

This keeps the core semantics and functionality of Squarkdown the same, but brings your usual speed and reliability improvements that come with Rust.

While I was at it, I also implemented some way overdue features that were too scary to implement in Ruby!

While this release means more stability for Squarkdown, there’s still a fair amount of stuff that isn’t yet implemented, so I’ll slowly be sorting those out over the next few releases.

### Breaking
- Squarkdown is now installable as a cross-platform binary from [crates.io](https://crates.io/crates/squarkdown) or [npm](https://www.npmjs.com/package/stranger-quarkdown), instead of requiring a local Ruby installation.
  - Install it with `cargo install squarkdown`/`npm install stranger-quarkdown`
  - Run it with `squarkdown`
- Squarkup configuration has been overhauled; see [config](#config)
- `+page.svelte` and `+page.js` bases have been removed, since they were unnecessary
- SCSS preprocessing has been removed, since it wasn’t that useful

### New
- Squarkdown now resolves links, rewriting internal links to other Markdown files or assets into links to webpages
  - Links with `%20`-encoded spaces are normalised to `-`
- Comment stripping when rendering
- Improved error messages with contexts, hints and diagnostics
- Safer path resolution, with stricter checks to ensure paths remain inside your repository
- `stranger-quarkdown` npm package exposes `PageData<"short">` and `PageData<"long">` types for `+page.ts` files

### Rendering
- Squarkdown now uses a proper context-aware Markdown parsing engine, instead of global RegEx substitutions, so `#SQUARK`s are properly handled inside code blocks!
- New `#SQUARK slash` squark, for removing content from rendered output

### Config
- Squarkdown now uses `squarkup.toml` instead of `squarkup.json`
  - Squarkdown also accepts a `squarkup.toml` in your project root, instead of `.squarkdown/squarkup.toml`
- Many config options have been renamed:
  - `opts / on-error` -> `errors.on-error`
  - `opts / on-no-dir` -> `errors.file-already-exists` (with semantic change)
  - `paths / dest` -> `out.folder`
  - `out / site-data` -> `out.site-data-path`
  - `assets / path` -> `assets.folder`
  - `assets / site-assets` -> `assets.site-assets-folder`
- New options:
  - `errors.strict` to enable stricter checks
  - `errors.link-broken` for broken link handling
  - `out.render-page-ts` to produce `+page.ts` files
  - `out.shorter-fields` to prefer shorter field names
  - `out.site-data-path` for where to export `site.json`
  - `format.preserve-heading` to preserve `# Heading`
  - `format.preserve-comments` to preserve `<!-- comments -->`
  - `format.externalise-links` (not yet implemented)


<br>


## v3.4.3

Squarkup Schema version: `5.0.10`

### Fixes
- `rake squark`: Fix dead error handling code when finding `squarkup.json`
- `rake squark`: Remove spurious "no file base found" errors
- `[fonts]`: Automatically replace ` ` with `+` in queries
- `rake init`: Fix incorrect key names
- `rake init`: Fix incorrect handling of extensions
- `rake init`: Fix incorrect path name in error message
- Print backtraces on errors


## v3.4.2

Squarkup Schema version: `5.0.10`

### Fixes
- `rake squark`: Correctly terminate when neither `paths / sources` nor `paths / exclude` provided in `squarkup.json`
- `rake squark`: Correctly include `.dir` and `.file` paths regardless of `paths / sources` settings
- File processing: Stricten RegEx parsing of fields so things like `| header =` can't be mistaken for `| head =`
- `rake init`: Fix improper escaping when selecting `.` for `paths / exclude`


## v3.4.1

Squarkup Schema version: `5.0.9`

### Fixes
- SCSS prep: Updated to use `includePaths` for compatibility with newer versions of SCSS
- SCSS prep: Remove unnecessary `.scss` extensions from `@use` statements
- Fonts prep: Handle empty `fonts / queries` edge case
- Fonts prep: When there’s no existing Google Fonts `<link>` query, inject it instead of silently no-opping
- `rake init`: fix issues
- Update gem dependencies


## v3.4.0

### Breaking
- Updated vulnerable dependencies

### Fixes
- Fix list and non-list distinguishing for arbitrary fields


<br>


## v3.3.3

### Fixes
- Distinguish between non-list and singleton list values for arbitrary fields


## v3.3.2

### Fixes
- Arbitrary fields auto-convert `-` in identifiers to `_` in exported metadata


## v3.3.1

### Fixes
- Fix arbitrary field processing
- Correctly export `rest` arbitrary fields in file data


## v3.3.0

### New
- Squarkdown now accepts values over multiple lines
- Squarkdown now accepts arbitrary fields in the squark charm after a `---` delimiter


<br>


## v3.2.5

### New
- Squarkdown now accepts spaces around `=` in squark charm, if you wish to align the `=` with extra whitespace


## v3.2.4

### New
- New options in CLI
- CLI now adds `$schema` field to exported JSON

### Fixes
- Visual, logic and fallback fixes for CLI
  - All `enter manually` options now ask for input
  - Output JSON no longer has comments or malformed syntax


## v3.2.3

### Fixes
- `@update` and `@update_display` fields for files are now correctly exposed
- `FileData.update_fields()` has more exhaustive RegEx checks for correct patterns


## v3.2.2

### New
- Added `ESC to exit` hint in CLI


## v3.2.1

### Fixes
- Fix syntax error in `rake init` script...


## v3.2.0

### Breaking
- Bumped Ruby version from `3.3.5` to `3.4.7`


<br>


## v3.1.1

### Fixes
- Data extraction now correctly exits when it encounters the closing `-->` of the squark charm.


## v3.1.0

### New
- The squark charm now supports an `update` field. Use `date` for the original writing/publish date of a page, and `update` for subsequent updates.


<br>


## v3.0.4

### Fixes
- [Fixes v3.0.2] Errors now pass the `repo_config:` parameter


## v3.0.3

### Fixes
- `rake init` now ignores `/stranger-quarkdown/`'s own `.squarkdown` folder.


## v3.0.2 [broken]

### Fixes
- Errors now correctly crash execution when `opts / on-error` is set to `kill`.


## v3.0.1

### Fixes
- Anchor links in Markdown now correctly have `.md` removed while keeping the `#anchor`.


## v3.0.0

### New
- All-new CLI for setting up Squarkdown in a project
- Revamped `squarkup.json` field names to be clearer and less ambiguous
  - Extensions for asset preprocessing can now be specified

### Breaking
- Renamed `shard` to `tag` (should’ve done this way sooner)

### Fixes
- Improved debug output
