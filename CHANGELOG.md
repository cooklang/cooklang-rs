# Change Log

## Unreleased - ReleaseDate
- `aisle::parse` and `aisle::parse_lenient` skip an empty name in an ingredient line (`apple|`, `apple||banana`) instead of keeping `""` as a name. A second empty name was reported as a duplicate ingredient `''`, and at the very end of the input it panicked, also in `parse_lenient`

## 0.24.3 - 2026-12-28
- `Metadata::nutrition()` reads the `nutrition:` mapping (`calories: 263 kcal`, `fat: 12 g`): each entry with the nutrient its key names, whatever the spelling, and its amount in the unit of that nutrient. What is not a known nutrient or not an amount is kept as written. bindings: `metadata_nutrition` (#92, #191)
- New `nutrition` module: the table of nutrients, their names and units, and the reading of amounts, moved from CookCLI, where it was written by @Tloxipeuhca (cooklang/cookcli#916)

## 0.24.2 - 2026-12-27
- `Metadata::get(StdKey)` and the accessors built on it fall back to the key's alternative names (`picture`/`images`/`pictures` for `image`, `introduction` for `description`, `tag` for `tags`, `serves`/`yield` for `servings`, ...) when the canonical key is missing; the canonical key still wins when both are present. bindings: `metadata_get_std(.images)` returns the first entry of a list (#132, #186 by @sujal712)
- A UTF-8 byte order mark at the start of a recipe is skipped, so the front matter (or `>>` metadata) on the first line is read instead of becoming a step. Spans still count it (#134, #181 by @Jetttyy777)
- A top-level pantry item with attributes (`salt = { quantity = "1%kg" }`) is read as an item of the `general` section, not as a section named after it. An inline table with any other key is still a section (#182 by @RamiNoodle733)
- Writing a pantry keeps `bought`, `expire` and `low` of `general` items (#182 by @RamiNoodle733)
- Top-level pantry items no longer replace the items of a `[general]` section (#182 by @RamiNoodle733)
- typescript: `parse` throws an `Error` with the rendered diagnostics for a recipe that does not parse (`Add @{} to the pan.`, `#pan{%}`), instead of panicking with `RuntimeError: unreachable`; repeated panics left the module unusable (#184, #185 by @mvanhorn)
- `Recipe::scale_to_target` with `servings` accepts a fractional target (`2.5`) instead of rounding it to a whole number (#183 by @Paradoxicaly)

## 0.24.1 - 2026-12-18
- Dependency updates only. The mobile and npm builds pick them up; nothing changes in the parser or the API

## 0.24.0 - 2026-12-17
- (breaking) Inline formatting in notes (spec proposal 0022): emphasis (`*text*`, `_text_`), strong emphasis (`**text**`, `__text__`) and links (`[text](destination)`) are read in `>` notes with the CommonMark 0.31.2 rules; nothing else of Markdown is. An escaped character (`\*`, `\_`, `\[`) never opens or closes formatting. Steps, metadata, section names and ingredient notes are unchanged
- (breaking) `Content::Text` holds a `Note` instead of a `String`: a list of `TextRun`s with `value` and optional `strong`, `emphasis` and `link`. `Note::text()` (and `Display`) gives the plain text, which for a note without formatting is the same string as before. `Content::unwrap_text` returns `&Note`
- Serialized, a text content keeps `{"type": "text", "value": <plain text>}` and adds `items` with the runs; JSON without `items` still deserializes. The plain `value` no longer contains the formatting delimiters
- `TextFragmentKind::Escaped` and `TextFragment::kind()`: the text of note blocks keeps escaped characters as their own fragments
- (breaking) bindings: `BlockNote` gains `items: [TextRun]`; `text` stays and is the plain text
- typescript: the `Content` type has `items` for text; the HTML renderer shows bold, italic and `http`/`https`/`mailto` links in notes
- Canonical tests v10: note cases, `notes` in the test runner
- (breaking) bindings: `parse_recipe` returns a parse error instead of panicking, which aborted the app on iOS. Swift gets a throwing `parseRecipe` (`CooklangError.Parse(reason:)`), Kotlin a `CooklangException`; `reason` is the rendered diagnostics (#176 by @SAY-5)
- bindings: UniFFI 0.33. The Kotlin bindings are generated with `java_8_compatible`, so they still run on Android 8 (API 26)

## 0.23.0 - 2026-11-28
- (breaking) Range values (`@garlic{2-3%cloves}`, `~{25-30%minutes}`) are core syntax (spec proposal 0011): they are parsed without `Extensions::RANGE_VALUES`, which now does nothing. The canonical parser (`CooklangParser::canonical()`, used by the Swift/Kotlin bindings' `parse_recipe`) and shopping list quantities return `Value::Range` where they returned text before. A range with a unit but no `%` (`{1-2 handfuls}`) still needs `ADVANCED_UNITS`
- The en dash `–` and em dash `—` are range separators like `-`, with or without extensions: `{2–3}` was text even with `RANGE_VALUES`. Ranges are written back with `-` (`Quantity::to_cooklang`), and a text value that reads as a range is escaped (`\1-2`)
- A range whose start is larger than its end (`{3-2}`) is kept as written, with a warning
- bindings: `combine_ingredients` and the other ingredient-list merges add a plain number to both ends of a range in the same unit, instead of keeping a `Number` and a `Range` group side by side (`@garlic{2}` + `@garlic{1-2}` is one `Range` group, 3-4)
- Canonical tests v9: range cases, `quantity: {start, end}` in the test runner
- Playground: the "Ranges" extension toggle is gone, as ranges are always on
- A scaling lock on an ingredient (`@salt{=1%tsp}`) no longer warns "Unnecessary scaling lock modifier" (#163 by @antocreadev)
- The crate builds with `default-features = false`: the aisle-only `IngredientList` methods are behind the `aisle` feature (#162 by @antocreadev)

## 0.22.0 - 2026-11-27
- (breaking) Shopping lists: `IngredientItem.quantity` is an `Option<Quantity>`, parsed with the recipe quantity grammar (no extensions) and written back with the new `Quantity::to_cooklang`. A quantity never makes a line fail to parse: what the grammar can't read as a number stays text. Rewriting a list normalises spellings (`0.50%kg` → `0.5%kg`, `2%` → `2`, `{}` → no braces, extra spaces collapsed, `{` inside text → a space); values are unchanged, and text is escaped so it reads back as the same text. The JSON shape of `IngredientItem` changes accordingly (`quantity` was a string)
- Names of free-hand shopping list items are never read as Cooklang: `#1 flour`, `~ramen` and `@milk` keep their names
- `IngredientList::add_shopping_item` adds a free-hand shopping list item under its own name
- Fix a debug-build panic on `\` followed by a multi-byte character (`\½`)
- (breaking) `cooklang-ingredient-parser`: `Amount::to_quantity`, `Amount::from_quantity`, `add_quantities` and `edit_text` work on `Quantity` instead of strings
- (breaking) bindings: shopping list ingredient quantities and the ingredient parser's quantities are `Amount` records; `amount_to_cooklang` gives the stored form. A fraction an app reads and writes back is written as a decimal (`1/2` → `0.5`), except one whose decimal would be long (`1/3` stays `1/3`). typescript: the same functions take and return `Quantity`; `quantity_to_cooklang` gives the stored form; `Number` is typed (and exported), so a `Quantity` can be built in TypeScript

## 0.21.0 - 2026-11-27
- New crate `cooklang-ingredient-parser`: parses typed ingredient lines ("Milk 2 l") into a name and amount, with aisle matching and an optional model hook; exposed in the Swift/Kotlin bindings and the JS package.

## 0.20.0 - 2026-11-25
- `Metadata::source()` reads the flat `source.name` and `source.url` keys, and `Metadata::author()` the flat `source.author` key, when `source` / `author` are missing (#159)
- Inline quantities keep unit symbols and surrounding punctuation: `230°C, or 200°C` finds both temperatures with their `°`, and trailing `.`, `,`, `)` stay in the step text instead of being dropped. `1/2-inch` is no longer read as `1 inch` (#100, #156 by @gerardo)
- Typst package for importing `.cook` files into Typst documents, in `typst/` (#84 by @padalev)
- (breaking) Dependency upgrades that change public types: `enum-map` 3 (`UnitsFile` prefixes), `strum` 0.28 (`FromStr` errors for unit enums). bindings: `uniffi` 0.32, so the generated Swift and Kotlin code changes
- npm: the package ships its wasm bindings again (#143, published as npm-only 0.19.1)

## 0.19.0 - 2026-09-30
- (breaking) Optional ingredients and cookware (`@?name`, `#?name`) are core syntax (spec proposal 0018): the `?` marker is parsed without `Extensions::COMPONENT_MODIFIERS`. The other modifiers still need the extension
- In `duplicate: ref` mode, optional and required components with the same name are no longer implicitly linked, instead of reporting a modifier conflict
- (breaking) Shopping lists: `RecipeItem` and `IngredientItem` gain an `optional` field for selection lines (`? name{quantity}`, `? ./path{n}`), parsed under a recipe reference and written before nested references. A selection line at the top level is a `TopLevelSelection` error
- (breaking) bindings: `Ingredient`, `Cookware` and shopping list items gain an `optional` field
- typescript: `ingredient_is_optional` and `cookware_is_optional` helpers; the HTML renderer marks optional items. Component `modifiers` are now kept when serializing to JS, so the `*_should_be_listed` helpers also work
- (breaking) `parser::Block` gains a `FrontMatter(Text)` variant; `build_ast` no longer panics (`todo!()`) on recipes with YAML front matter
- Playground redesign (#106)

## 0.17.3
- Fixes references components by @mawo66 in https://github.com/cooklang/cooklang-rs/pull/81

## 0.17.0
- Softens YAML frontmatter parsing by @dubadub in https://github.com/cooklang/cooklang-rs/pull/57
- Adds pantry config

## 0.16.6 - 2025/08/11

- (breaking) Remove generics from `Recipe`. Now recipes are scalable multiple times.
- (breaking) Remove `Recipe::default_scale`.
- (breaking) Scaling is now infallible, text values are ignored. Removed
  `ScaleOutcome`, if this functionality was needed, it can easily
  be replaced by checking if the quatity is text or not scalable.
- Cookware now can have full quantities with units, not just values.
- Servings value in metadata now isn't a vector

## 0.16.3 - 2025/07/28

- Fixes scaling behavior in metadata servings by @dubadub in https://github.com/cooklang/cooklang-rs/pull/43
- Adds lenient aisle parsing to allow more flexible formatting by @dubadub in https://github.com/cooklang/cooklang-rs/pull/44
- Softens canonical parser to reduce strictness on edge cases by @dubadub in https://github.com/cooklang/cooklang-rs/pull/45

## 0.16.1 - 2025/05/27

- Adds references support into IngredientList by @dubadub in https://github.com/cooklang/cooklang-rs/pull/36

## 0.16.0 - 2025/03/27

- Correct spelling `ouput` -> `output` and `bunlded` -> `bundled` by @melusc in https://github.com/cooklang/cooklang-rs/pull/31
- Don't hide servings for input by default in playground by @melusc in https://github.com/cooklang/cooklang-rs/pull/32
- Enable scaling according to new spec changes by @dubadub in https://github.com/cooklang/cooklang-rs/pull/30
- Allow referencing other recipes by @dubadub in https://github.com/cooklang/cooklang-rs/pull/34
- (breaking) Use floating value for scaling factor instead of base and target
  servings by @dubadub in https://github.com/cooklang/cooklang-rs/pull/35

## 0.15.0 - 2025/01/14

- Add support in `cooklang::metadata` for [canonical
  metadata](https://cooklang.org/docs/spec/#canonical-metadata), making it
  easier to query these keys and expected values.
- Add warnings for missused canonical metadata keys.
- Improve custom checks for metadata keys. Now they can choose to skip the
  included checks too.
- Fix ingredients aliases from aisle configuration not being merged in
  `IngredientList`. (#24 @kaylee-kiako)
- Remove many dependencies, binaries should be smaller.
- (breaking) Change `Quantity` API.
  - `value` is not a getter.
  - `unit` returns the unit text
  - `unit_info` (new method) returns the `Unit` value with a runtime lookup.
- (breaking) Rename `TEMPERATURE` extension with `INLINE_QUANTITIES`. Now all
  inline quantities are found, not only temperatures. You may need to update
  your application to handle this.

## 0.14.0 - 2024/12/11

- Add YAML frontmatter for metadata. Deprecate old style metadata keys with the
  `>>` syntax. This also comes with changes in the `cooklang::metadata` module.
- Add deprecation and how to fix warnings when using old style metadata.
- Remove `MULTILINE_STEPS`, `COMPONENT_NOTE`, `SECTIONS` and `TEXT_STEPS`
  **extensions** as they are now part of the cooklang specification and are
  always enabled.

## 0.13.3 - 2024/08/12
- Replace `ariadne` dependency with `codesnake`. Because of this, errors may
  have some minor differences.

## 0.13.2 - 2024/04/07
- Fixed name and url parsing in `author` and `source` special metadata keys.
  Before, the name was too restrictive and some names could be miss interpreted
  as URLs. (thanks to @Someone0nEarth)

## 0.13.1
### Fixed
- Panic when parsing just metadata.

## 0.13.0
### Features
- The parser now has the option to check every metadata entry with a custom
  function. See `ParseOptions`.

### Breaking
- Replace recipe ref checks API with `ParseOptions`. This now also holds the
  metadata validator.
- Tags are no longer check. Use a custom entry validator if you need it.

## 0.12.0 - 2024-01-13
### Features
- Special metadata keys are now an extension.
- Improve `Metadata` memory layout and interface.
- Emoji can now also be a shortcode like `:taco:`.

### Breaking
- (De)Serializing `ScaleOutcome` was not camel case, so (de)serialization has changed
  from previous versions.
- (De)Serializing format change of `Metadata` special values. Now all special
  key values whose parsed values have some different representation are under
  the `special` field.
- Removed all fields except `map` from `Metadata`, now they are methods.

## 0.11.1 - 2023-12-28
### Fixed
- Add missing auto traits to `SourceReport` and all of it's dependent structs.
  Notably, it was missing `Send` and `Sync`, which were implemented in
  previous releases.

## 0.11.0 - 2023-12-26
### Breaking changes
- Remove `PassResult::take_output`.
- `Metadata::map_filtered` now returns an iterator instead of a copy of the map.

### Fixed
- Implement `Clone` for `PassResult`.

## 0.10.0 - 2023-12-17
### Breaking changes
- Reworked intermediate references. Index is gone, now you reference the step or
  section number directly. Text steps can't be referenced now.
- Rename `INTERMEDIATE_INGREDIENTS` extension to `INTERMEDIATE_PREPARATIONS`.
- Sections now holds content: steps and text blocks. This makes a clear
  distinction between the old regular steps and text steps which have been
  removed.
- Remove name from `Recipe`. The name in cooklang is external to the recipe and
  up to the library user to handle it.
- Remove `analysis::RecipeContent`. Now `analysis::parse_events` returns a
  `ScalableRecipe` directly.
- Change the return type of the recipe ref checker.
- Reworked error model.
- Removed `Ingredient::total_quantity`.
- Change `Cookware::group_amounts` return type.
- Several changes in UnitsFile:
  - System is no longer set when declaring a unit with an unspecified system as best of a specific system.
  - `extend.names`, `extend.aliases` and `extend.symbols` are now combined in `extend.units`.
- Removed `UnitCount` and `Converter::unit_count_detailed`.
- Removed `hide_warnings` arg from `SourceReport` `write`, `print` and `eprint` methods.
  Use `SourceReport::zip` or `SourceReport::remove_warnings`.

### Features
- New warning for bad single word names. It could be confusing not getting any
  result because of a unsoported symbol there.
- Improve redundant modifiers warnings.
- Recipe not found warning is now customizable from the result of the recipe ref
  checker.
- Unknown special metadata keys are now added to the metadata.
- Advanced units removal of `%` now supports range values too.
- New error for text value in a timer with the advanced units extension.
- Special metadata keys for time, now use the configured time units. When no
  units are loaded, fallback unit times are used just for this.
- Bundled units now includes `secs` and `mins` as aliases to seconds and
  minutes.
- New warning for overriding special recipe total time with composed time and
  vice versa.
- Added `ScaledRecipe::group_cookware`.
- Rework `GroupedQuantity` API and add `GroupedValue`.
- Ignored ingredients in text mode are now added as text.
- Several features in UnitsFile to make it more intuitive:
  - The best unit of a system can now be from any system. It's up to the user if
    they want to mix them.
  - New `extend.units`, which allows to edit the conversions.
  - Improve and actually make usable the fractions configuration. Now with an
    `all` and `quantity.<physical_quantity>` options.
- An empty unit after the separator (%) is now a warning and it counts as there
  is no unit.
- Added `SourceReport::remove_warnings`.

### Fixed
- Text steps were ignored in `components` mode.
- Scale text value error was firing for all errors marked with `*`.
- Even though number values for quantities were decimal, a big integer would
  fail to parse. That's no more the case. If it's too big, it will only fail in
  a fraction.
- Incorrect behaviour with single word components that started with a decimal
  number.

## 0.9.0 - 2023-10-07
### Features
- Better support for fractions in the parser.
- `Quantity` `convert`/`fit` now tries to use a fractional value when needed.

### Changes
- Use US customary units for imperial units in the bundled `units.toml` file.
- Expose more `Converter` methods.

### Breaking changes
- Several model changes from struct enums to tuple enums and renames.

## 0.8.0 - 2023-09-26
### Features
- New warnings for metadata and sections blocks that failed to parse and are
  treated as text.
### Breaking changes
- The `servings` metadata value now rejects when a duplicate amount is given
  ```
  >> servings: 14 | 14   -- this rejects and raise a warning
  ```
- `CooklangError`, `CooklangWarning`, `ParserError`, `ParserWarning`,
  `AnalysisError`, `AnalysisWarning`, `MetadataError` and `Metadata` are now
  `non_exhaustive`.
### Fixed
- `Metadata::map_filtered` was filtering `slug`, an old special key.

## 0.7.1 - 2023-08-28
### Fixed
- Only the first temperature in a parser `Text` event was being parsed
