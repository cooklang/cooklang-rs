use cooklang::CooklangParser;
use indoc::indoc;

#[test]
fn test_invalid_yaml_frontmatter_becomes_warning() {
    let input = indoc! {r#"
        ---
        title: Test Recipe
        tags: [test
        invalid yaml here
        ---
        
        This is a test recipe with invalid YAML frontmatter.
        
        @eggs{2} and @butter{1%tbsp}
    "#};

    let result = cooklang::parse(input);

    // Should not fail to parse
    assert!(
        result.output().is_some(),
        "Recipe should parse successfully despite invalid YAML"
    );

    let recipe = result.output().unwrap();
    let warnings = result.report();

    // Should have warnings about invalid YAML
    assert!(
        !warnings.is_empty(),
        "Should have warnings about invalid YAML"
    );

    // The frontmatter should be ignored, so metadata should be empty
    assert!(
        recipe.metadata.map.is_empty(),
        "Metadata should be empty when YAML is invalid"
    );

    // Should still parse the recipe content
    assert_eq!(
        recipe.ingredients.len(),
        2,
        "Should still parse ingredients"
    );
    assert_eq!(recipe.ingredients[0].name, "eggs");
    assert_eq!(recipe.ingredients[1].name, "butter");
}

#[test]
fn test_valid_yaml_frontmatter_still_works() {
    let input = indoc! {r#"
        ---
        title: Test Recipe
        tags: [test, recipe]
        prep_time: 10 min
        ---
        
        This is a test recipe with valid YAML frontmatter.
        
        @eggs{2} and @butter{1%tbsp}
    "#};

    let result = cooklang::parse(input);

    // Should parse successfully
    assert!(
        result.output().is_some(),
        "Recipe should parse successfully"
    );

    let recipe = result.output().unwrap();

    // Metadata should be parsed
    assert!(
        !recipe.metadata.map.is_empty(),
        "Metadata should not be empty"
    );
    assert_eq!(
        recipe.metadata.map.get("title").and_then(|v| v.as_str()),
        Some("Test Recipe"),
        "Title should be parsed correctly"
    );

    // Should still parse the recipe content
    assert_eq!(recipe.ingredients.len(), 2, "Should parse ingredients");
    assert_eq!(recipe.ingredients[0].name, "eggs");
    assert_eq!(recipe.ingredients[1].name, "butter");
}

#[test]
fn test_invalid_yaml_with_colon_in_value() {
    let input = indoc! {r#"
        ---
        title: Recipe: with colon
        description: This has: many: colons
        tags: [unclosed
        ---
        
        @flour{2%cups}
    "#};

    let result = cooklang::parse(input);

    // Should not fail to parse
    assert!(
        result.output().is_some(),
        "Recipe should parse successfully despite invalid YAML"
    );

    let recipe = result.output().unwrap();
    let warnings = result.report();

    // Should have warnings
    assert!(
        !warnings.is_empty(),
        "Should have warnings about invalid YAML"
    );

    // Metadata should be empty due to invalid YAML
    assert!(
        recipe.metadata.map.is_empty(),
        "Metadata should be empty when YAML is invalid"
    );

    // Should still parse ingredients
    assert_eq!(recipe.ingredients.len(), 1);
    assert_eq!(recipe.ingredients[0].name, "flour");
}

#[test]
fn test_completely_malformed_yaml() {
    let input = indoc! {r#"
        ---
        { this is not valid yaml at all }}}
        : : : :
        ---
        
        Simple recipe with @salt and @pepper
    "#};

    let result = cooklang::parse(input);

    // Should not fail to parse
    assert!(
        result.output().is_some(),
        "Recipe should parse successfully despite malformed YAML"
    );

    let recipe = result.output().unwrap();
    let warnings = result.report();

    // Should have warnings
    assert!(
        !warnings.is_empty(),
        "Should have warnings about invalid YAML"
    );

    // Should contain information about invalid YAML in warning
    let warning_str = format!("{warnings:?}");
    assert!(
        warning_str.contains("Invalid YAML") || warning_str.contains("invalid YAML"),
        "Warning should mention invalid YAML"
    );

    // Metadata should be empty
    assert!(
        recipe.metadata.map.is_empty(),
        "Metadata should be empty when YAML is invalid"
    );

    // Should still parse the recipe
    assert_eq!(recipe.ingredients.len(), 2);
    assert_eq!(recipe.ingredients[0].name, "salt");
    assert_eq!(recipe.ingredients[1].name, "pepper");
}

const BOM: &str = "\u{feff}";

/// Byte range of every label in the report
fn label_spans(report: &cooklang::error::SourceReport) -> Vec<(usize, usize)> {
    report
        .iter()
        .flat_map(|diag| &diag.labels)
        .map(|(span, _)| (span.start(), span.end()))
        .collect()
}

#[test]
fn bom_before_frontmatter_is_skipped() {
    let input = "\u{feff}---\ntitle: T\n---\n\nMix @flour{2%cups}.\n";

    for parser in [CooklangParser::default(), CooklangParser::canonical()] {
        let recipe = parser.parse(input).unwrap_output();
        assert_eq!(recipe.metadata.title(), Some("T"));
        assert_eq!(recipe.sections.len(), 1);
        assert_eq!(recipe.sections[0].content.len(), 1, "only the real step");

        let metadata = parser.parse_metadata(input).unwrap_output();
        assert_eq!(metadata.title(), Some("T"));
    }
}

#[test]
fn bom_before_old_style_metadata_is_skipped() {
    let input = "\u{feff}>> title: T\n\nMix @flour{2%cups}.\n";
    let parser = CooklangParser::canonical();

    let recipe = parser.parse(input).unwrap_output();
    assert_eq!(recipe.metadata.title(), Some("T"));
    assert_eq!(recipe.sections[0].content.len(), 1, "only the real step");

    let metadata = parser.parse_metadata(input).unwrap_output();
    assert_eq!(metadata.title(), Some("T"));
}

#[test]
fn spans_include_the_bom() {
    // bad YAML, bad metadata value, old style metadata, and an error in a step
    for input in [
        "---\ntitle: T\ntags: [test\n---\n\nMix.\n",
        "---\ntitle: T\nservings: []\n---\n\nMix.\n",
        ">> title: T\n\nMix.\n",
        "---\ntitle: T\n---\n\nMix @flour{2%}.\n",
        "Mix @flour{2%}.\n",
    ] {
        let without = label_spans(cooklang::parse(input).report());
        let with = label_spans(cooklang::parse(&format!("{BOM}{input}")).report());

        assert!(!without.is_empty(), "no labels for {input:?}");
        let shifted: Vec<_> = without
            .iter()
            .map(|(start, end)| (start + BOM.len(), end + BOM.len()))
            .collect();
        assert_eq!(with, shifted, "{input:?}");
    }
}

#[test]
fn bom_is_only_skipped_at_the_start() {
    let input = "---\ntitle: a\u{feff}b\n---\n\nMix\u{feff} it.\n";
    let recipe = cooklang::parse(input).unwrap_output();
    assert_eq!(recipe.metadata.title(), Some("a\u{feff}b"));
    let text = serde_json::to_string(&recipe.sections).unwrap();
    assert!(text.contains("Mix\u{feff} it."), "{text}");

    // not at the start, so not a fence
    for input in [
        "\n\u{feff}---\ntitle: T\n---\n\nMix.\n",
        "\u{feff}\u{feff}---\ntitle: T\n---\n\nMix.\n",
    ] {
        let recipe = cooklang::parse(input).unwrap_output();
        assert_eq!(recipe.metadata.title(), None, "{input:?}");
    }
}
