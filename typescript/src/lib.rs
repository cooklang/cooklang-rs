use cooklang::ast::build_ast;
use cooklang::error::SourceReport;
use cooklang::metadata::{CooklangValueExt, NameAndUrl, RecipeTime, Servings, StdKey};
use cooklang::{parser::PullParser, quantity, Cookware, Extensions, GroupedQuantity, Ingredient};
use cooklang::{Converter, CooklangParser, IngredientReferenceTarget, Item};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write;
use tsify::Tsify;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn version() -> String {
    include_str!(concat!(env!("OUT_DIR"), "/version")).to_string()
}

// wasm cannot export pure tuples yet
#[derive(Tsify, Serialize)]
#[tsify(into_wasm_abi)]
pub struct GroupedIndexAndQuantity {
    index: usize,
    quantity: GroupedQuantity,
}

#[wasm_bindgen]
pub struct Parser {
    parser: CooklangParser,
    load_units: bool,
    extensions: Extensions,
}

#[derive(Tsify, Serialize, Deserialize)]
pub struct InterpretedMetadata {
    #[tsify(optional)]
    title: Option<String>,
    #[tsify(optional)]
    description: Option<String>,
    #[tsify(optional)]
    tags: Option<Vec<String>>,
    #[tsify(optional)]
    author: Option<NameAndUrl>,
    #[tsify(optional)]
    source: Option<NameAndUrl>,
    #[tsify(optional, type = "any")]
    course: Option<serde_yaml::Value>,
    #[tsify(optional)]
    time: Option<RecipeTime>,
    #[tsify(optional)]
    servings: Option<Servings>,
    #[tsify(optional, type = "any")]
    difficulty: Option<serde_yaml::Value>,
    #[tsify(optional, type = "any")]
    cuisine: Option<serde_yaml::Value>,
    #[tsify(optional, type = "any")]
    diet: Option<serde_yaml::Value>,
    #[tsify(optional, type = "any")]
    images: Option<serde_yaml::Value>,
    #[tsify(optional)]
    locale: Option<(String, Option<String>)>,

    #[tsify(type = "Record<any, any>")]
    custom: HashMap<serde_yaml::Value, serde_yaml::Value>,
}

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
pub struct ScaledRecipeWithReport {
    recipe: cooklang::Recipe,
    metadata: InterpretedMetadata,
    report: String,
}

#[wasm_bindgen]
impl Parser {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            parser: CooklangParser::new(Extensions::all(), Converter::bundled()),
            load_units: true,
            extensions: Extensions::all(),
        }
    }

    #[wasm_bindgen(getter)]
    pub fn load_units(&self) -> bool {
        self.load_units
    }
    #[wasm_bindgen(setter)]
    pub fn set_load_units(&mut self, load: bool) {
        self.load_units = load;
        self.update_parser();
    }

    #[wasm_bindgen(getter)]
    pub fn extensions(&self) -> u32 {
        self.extensions.bits()
    }
    #[wasm_bindgen(setter)]
    pub fn set_extensions(&mut self, bits: u32) {
        self.extensions = Extensions::from_bits_truncate(bits);
        self.update_parser();
    }

    pub fn parse_events(&self, input: &str) -> String {
        let mut s = String::new();
        let events = PullParser::new(input, self.extensions);
        for e in events {
            writeln!(s, "{e:#?}").unwrap();
        }
        s
    }

    pub fn parse_ast(&self, input: &str, json: bool) -> FallibleResult {
        let events = PullParser::new(input, self.extensions);
        let (ast, report) = build_ast(events).into_tuple();
        let value = match ast {
            Some(ast) => {
                if json {
                    serde_json::to_string_pretty(&ast).unwrap()
                } else {
                    format!("{ast:#?}")
                }
            }
            None => "<no output>".to_string(),
        };
        FallibleResult::new(value, report, input)
    }

    /// Parses a recipe. Throws an `Error` with the rendered diagnostics when the
    /// recipe has errors that leave no output.
    pub fn parse(
        &self,
        input: &str,
        scale: Option<f64>,
    ) -> Result<ScaledRecipeWithReport, JsError> {
        let (recipe, report) = self.parser.parse(input).into_tuple();
        let Some(mut recipe) = recipe else {
            let mut reason = Vec::new();
            report
                .write("recipe", input, false, &mut reason)
                .expect("writing to a Vec does not fail");
            return Err(JsError::new(&String::from_utf8_lossy(&reason)));
        };

        let report = display_report(report, input);

        if let Some(scale) = scale {
            recipe.scale(scale, self.parser.converter());
        }

        let metadata = InterpretedMetadata {
            title: recipe.metadata.title().map(str::to_string),
            description: recipe.metadata.description().map(str::to_string),
            tags: recipe
                .metadata
                .tags()
                .map(|v| v.iter().map(|s| s.to_string()).collect()),
            author: recipe.metadata.author(),
            source: recipe.metadata.source(),
            course: recipe.metadata.get(StdKey::Course).cloned(),
            time: recipe.metadata.time(self.parser.converter()),
            servings: recipe.metadata.servings(),
            difficulty: recipe.metadata.get(StdKey::Difficulty).cloned(),
            cuisine: recipe.metadata.get(StdKey::Cuisine).cloned(),
            diet: recipe.metadata.get(StdKey::Diet).cloned(),
            images: recipe.metadata.get(StdKey::Images).cloned(),
            locale: recipe
                .metadata
                .locale()
                .map(|(a, b)| (a.to_string(), b.map(str::to_string))),
            custom: recipe
                .metadata
                .map_filtered()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        };

        let data = ScaledRecipeWithReport {
            recipe,
            metadata,
            report,
        };
        Ok(data)
    }

    /// returns vector of indices in r.recipe.ingredients and their quantities
    pub fn group_ingredients(&self, r: &ScaledRecipeWithReport) -> Vec<GroupedIndexAndQuantity> {
        r.recipe
            .group_ingredients(self.parser.converter())
            .into_iter()
            .map(|r| GroupedIndexAndQuantity {
                index: r.index,
                quantity: r.quantity,
            })
            .collect()
    }

    /// returns vector of indices in r.recipe.cookware and their quantities
    pub fn group_cookware(&self, r: &ScaledRecipeWithReport) -> Vec<GroupedIndexAndQuantity> {
        r.recipe
            .group_cookware(self.parser.converter())
            .into_iter()
            .map(|r| GroupedIndexAndQuantity {
                index: r.index,
                quantity: r.quantity,
            })
            .collect()
    }

    pub fn parse_full(&self, input: &str, json: bool) -> FallibleResult {
        let (recipe, report) = self.parser.parse(input).into_tuple();
        let value = match recipe {
            Some(r) => {
                if json {
                    serde_json::to_string_pretty(&r).unwrap()
                } else {
                    format!("{r:#?}")
                }
            }
            None => "<no output>".to_string(),
        };
        FallibleResult::new(value, report, input)
    }

    pub fn parse_render(&self, input: &str, scale: Option<f64>) -> FallibleResult {
        let (recipe, report) = self.parser.parse(input).into_tuple();
        let value = match recipe {
            Some(mut r) => {
                if let Some(scale) = scale {
                    r.scale(scale, self.parser.converter())
                }
                render(r, self.parser.converter())
            }
            None => "<no output>".to_string(),
        };
        FallibleResult::new(value, report, input)
    }

    pub fn std_metadata(&self, input: &str) -> FallibleResult {
        let (meta, report) = self.parser.parse_metadata(input).into_tuple();
        let value = match meta {
            Some(m) => {
                #[derive(Debug)]
                #[allow(dead_code)]
                struct StdMeta<'a> {
                    tags: Option<Vec<std::borrow::Cow<'a, str>>>,
                    author: Option<NameAndUrl>,
                    source: Option<NameAndUrl>,
                    time: Option<RecipeTime>,
                    servings: Option<cooklang::metadata::Servings>,
                    locale: Option<(&'a str, Option<&'a str>)>,
                }
                let val = StdMeta {
                    tags: m.tags(),
                    author: m.author(),
                    source: m.source(),
                    time: m.time(self.parser.converter()),
                    servings: m.servings(),
                    locale: m.locale(),
                };
                format!("{val:#?}")
            }
            None => "<no output>".to_string(),
        };
        FallibleResult::new(value, report, input)
    }
}

impl Parser {
    fn build_parser(&self) -> CooklangParser {
        let ext = self.extensions;
        let converter = if self.load_units {
            Converter::bundled()
        } else {
            Converter::empty()
        };
        CooklangParser::new(ext, converter)
    }

    fn update_parser(&mut self) {
        self.parser = self.build_parser();
    }
}

fn display_report(report: SourceReport, input: &str) -> String {
    let mut buf = Vec::new();
    report.write("playground", input, true, &mut buf).unwrap();
    let ansi_error = String::from_utf8_lossy(&buf);
    ansi_to_html::convert(&ansi_error).unwrap_or_else(|_| ansi_error.into_owned())
}

#[wasm_bindgen(getter_with_clone)]
pub struct FallibleResult {
    pub value: String,
    pub error: String,
}

impl FallibleResult {
    pub fn new(value: String, report: SourceReport, input: &str) -> Self {
        let error = display_report(report, input);
        FallibleResult { value, error }
    }
}

#[wasm_bindgen]
pub fn ingredient_should_be_listed(this: &Ingredient) -> bool {
    this.modifiers().should_be_listed()
}

/// Whether the ingredient is marked optional (`@?name`)
#[wasm_bindgen]
pub fn ingredient_is_optional(this: &Ingredient) -> bool {
    this.modifiers().is_optional()
}

#[wasm_bindgen]
pub fn ingredient_display_name(this: &Ingredient) -> String {
    this.display_name().to_string()
}

#[wasm_bindgen]
pub fn cookware_should_be_listed(this: &Cookware) -> bool {
    this.modifiers().should_be_listed()
}

/// Whether the cookware item is marked optional (`#?name`)
#[wasm_bindgen]
pub fn cookware_is_optional(this: &Cookware) -> bool {
    this.modifiers().is_optional()
}

#[wasm_bindgen]
pub fn cookware_display_name(this: &Cookware) -> String {
    this.display_name().to_string()
}

#[wasm_bindgen]
pub fn grouped_quantity_is_empty(this: &GroupedQuantity) -> bool {
    this.is_empty()
}

#[wasm_bindgen]
pub fn grouped_quantity_display(this: &GroupedQuantity) -> String {
    this.to_string()
}

#[wasm_bindgen]
pub fn quantity_display(this: &quantity::Quantity) -> String {
    this.to_string()
}

fn render(r: cooklang::Recipe, converter: &Converter) -> String {
    let ingredient_list = r.group_ingredients(converter);
    let cookware_list = r.group_cookware(converter);
    maud::html! {
        @if !r.metadata.map.is_empty() {
            ul {
                @for (key, value) in &r.metadata.map {
                    li.metadata {
                        span.key { (key.as_str_like().unwrap_or_else(|| format!("{key:?}").into())) } ":" (value.as_str_like().unwrap_or_else(|| format!("{value:?}").into()))
                    }
                }
            }

            hr {}
        }

        @if !ingredient_list.is_empty() {
            h2 { "Ingredients:" }
            ul {
                @for entry in &ingredient_list {
                    @if entry.ingredient.modifiers().should_be_listed() {
                        li {
                            b { (entry.ingredient.display_name()) }
                            @if !entry.quantity.is_empty() {": " (entry.quantity) }
                            @if let Some(n) = &entry.ingredient.note { " (" (n) ")" }
                            @if entry.ingredient.modifiers().is_optional() { " " i { "(optional)" } }
                        }
                    }
                }
            }
        }
        @if !r.cookware.is_empty() {
            h2 { "Cookware:" }
            ul {
                @for entry in &cookware_list {
                    @if entry.cookware.modifiers().should_be_listed() {
                        li {
                            b { (entry.cookware.display_name()) }
                            @if !entry.quantity.is_empty() { ": " (entry.quantity) }
                            @if let Some(n) = &entry.cookware.note { " (" (n) ")" }
                            @if entry.cookware.modifiers().is_optional() { " " i { "(optional)" } }
                        }
                    }
                }
            }
        }
        @if !cookware_list.is_empty() || !ingredient_list.is_empty() {
            hr {}
        }
        @for (s_index, section) in r.sections.iter().enumerate() {
            @let s_num = s_index + 1;
            @if let Some(name) = &section.name {
                h3 { "(" (s_num) ") " (name) }
            } @else if r.sections.len() > 1 {
                h3 { "Section " (s_num) }
            }

            @for content in &section.content {
                @match content {
                    cooklang::Content::Text(note) => p { (render_note(note)) },
                    cooklang::Content::Step(s) => p {
                        b { (s.number) ". " }
                        @for item in &s.items {
                            @match item {
                                Item::Ingredient { index } => {
                                    @let igr = &r.ingredients[*index];
                                    span.ingredient {
                                        (igr.display_name())
                                        @if let Some(q) = &igr.quantity {
                                            i { "(" (q) ")" }
                                        }
                                        @if let Some((index, target)) = &igr.relation.references_to() {
                                            @match target {
                                                IngredientReferenceTarget::Step => {
                                                    i { "(from step " (section.content[*index].unwrap_step().number) ")" }
                                                }
                                                IngredientReferenceTarget::Section => {
                                                    @let sect = *index + 1;
                                                    i { "(from section " (sect) ")" }
                                                }
                                                _ => {}
                                            }
                                        }
                                    }
                                }
                                Item::Cookware { index } => {
                                    @let cw = &r.cookware[*index];
                                    span.cookware {
                                        (cw.display_name())
                                        @if let Some(q) = &cw.quantity {
                                            i { "(" (q) ")" }
                                        }
                                    }
                                }
                                Item::Timer { index } => {
                                    @let tm = &r.timers[*index];
                                    span.timer {
                                        @if let Some(name) = &tm.name {
                                            "(" (name) ")"
                                        }
                                        @if let Some(q) = &tm.quantity {
                                            i { (q) }
                                        }
                                    }
                                }
                                Item::InlineQuantity { index } => {
                                    @let q = &r.inline_quantities[*index];
                                    i.temp { (q) }
                                }
                                Item::Text { value } => {
                                    (value)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
        .into_string()
}

/// Parses one typed ingredient line; `aisle_text` is the aisle.conf content.
#[wasm_bindgen]
pub fn parse_ingredient(
    line: &str,
    aisle_text: Option<String>,
) -> cooklang_ingredient_parser::ParsedIngredient {
    let aisle = aisle_text
        .as_deref()
        .and_then(|t| cooklang::aisle::parse_lenient(t).into_output());
    cooklang_ingredient_parser::parse_ingredient(line, aisle.as_ref(), None)
}

/// Parses pasted text, one result per kept line.
#[wasm_bindgen]
pub fn parse_ingredient_list(
    text: &str,
    aisle_text: Option<String>,
) -> Vec<cooklang_ingredient_parser::ParsedIngredient> {
    let aisle = aisle_text
        .as_deref()
        .and_then(|t| cooklang::aisle::parse_lenient(t).into_output());
    cooklang_ingredient_parser::parse_ingredient_list(text, aisle.as_ref(), None)
}

/// The line that makes an item from a name and a stored quantity: "Milk" and
/// 2 l give "Milk 2 l".
#[wasm_bindgen]
pub fn ingredient_edit_text(name: &str, quantity: Option<quantity::Quantity>) -> String {
    cooklang_ingredient_parser::edit_text(name, quantity.as_ref())
}

/// The sum of two stored quantities (2 l + 1 l = 3 l). `undefined` means no
/// quantity (both absent); quantities that cannot be added throw.
#[wasm_bindgen]
pub fn add_ingredient_quantities(
    a: Option<quantity::Quantity>,
    b: Option<quantity::Quantity>,
) -> Result<Option<quantity::Quantity>, JsError> {
    cooklang_ingredient_parser::add_quantities(a.as_ref(), b.as_ref())
        .map_err(|_| JsError::new("the two quantities cannot be added"))
}

/// A quantity in Cooklang brace syntax, without the braces, as a shopping
/// list stores it: "2%l", "1/2%cup", "a pinch".
#[wasm_bindgen]
pub fn quantity_to_cooklang(quantity: quantity::Quantity) -> String {
    quantity.to_cooklang()
}

/// An ingredient name as a typed line would write it, without its amount.
#[wasm_bindgen]
pub fn cleaned_ingredient_name(raw: &str) -> String {
    cooklang_ingredient_parser::cleaned_name(raw)
}

/// The quantity to store for a parsed amount, its value rounded to six
/// decimals; `undefined` if it rounds to zero.
#[wasm_bindgen]
pub fn ingredient_amount_quantity(value: f64, unit: Option<String>) -> Option<quantity::Quantity> {
    cooklang_ingredient_parser::Amount { value, unit }.to_quantity()
}

/// The chip text of a parsed amount: "2 l", "x3".
#[wasm_bindgen]
pub fn ingredient_amount_chip(value: f64, unit: Option<String>) -> String {
    cooklang_ingredient_parser::Amount { value, unit }.chip_text()
}

/// HTML of a note: bold and italic runs, and links for the destinations that
/// are safe to open outside the recipe (`http:`, `https:`, `mailto:`).
/// Consecutive runs with the same destination are one link. Other
/// destinations, including paths to recipes, which can't be resolved here,
/// show their text only.
fn render_note(note: &cooklang::Note) -> maud::Markup {
    let runs = &note.items;
    let mut groups: Vec<&[cooklang::TextRun]> = Vec::new();
    let mut start = 0;
    for i in 1..=runs.len() {
        if i == runs.len() || runs[i].link != runs[start].link {
            groups.push(&runs[start..i]);
            start = i;
        }
    }
    maud::html! {
        @for group in groups {
            @let text = maud::html! {
                @for run in group {
                    @if run.strong && run.emphasis { b { i { (run.value) } } }
                    @else if run.strong { b { (run.value) } }
                    @else if run.emphasis { i { (run.value) } }
                    @else { (run.value) }
                }
            };
            @match group[0].link.as_deref().filter(|d| is_external_link(d)) {
                Some(destination) => a href=(destination) target="_blank" rel="noopener noreferrer" { (text) },
                None => (text),
            }
        }
    }
}

fn is_external_link(destination: &str) -> bool {
    let lower = destination.trim_start().to_ascii_lowercase();
    ["http:", "https:", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note_html(input: &str) -> String {
        let recipe = CooklangParser::new(Extensions::empty(), Converter::empty())
            .parse(input)
            .into_output()
            .unwrap();
        render(recipe, &Converter::empty())
    }

    #[test]
    fn note_formatting_is_rendered() {
        let html = note_html("> **Tip:** use *fresh* <herbs>");
        assert!(
            html.contains("<p><b>Tip:</b> use <i>fresh</i> &lt;herbs&gt;</p>"),
            "{html}"
        );
    }

    #[test]
    fn external_link_is_one_anchor() {
        let html = note_html("> See [the **shaping** guide](https://example.com/a?b=1&c=2).");
        assert!(
            html.contains(r#"<a href="https://example.com/a?b=1&amp;c=2" target="_blank" rel="noopener noreferrer">the <b>shaping</b> guide</a>."#),
            "{html}"
        );
    }

    #[test]
    fn other_destinations_are_text() {
        for dest in [
            "javascript:alert(1)",
            "data:text/html,x",
            "//example.com",
            "./Dough.cook",
            "<>",
        ] {
            let html = note_html(&format!("> [click]({dest})"));
            assert!(!html.contains("<a "), "{dest}: {html}");
            assert!(html.contains("<p>click</p>"), "{dest}: {html}");
        }
        assert!(note_html("> [mail](MAILTO:a@b.c)").contains(r#"<a href="MAILTO:a@b.c""#));
    }
}
