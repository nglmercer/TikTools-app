//! Unit tests for discovery, extraction, compilation and plugin styles.

use std::{fs, path::PathBuf};

use utilitycss_compiler::CandidateInput;

use super::*;
use crate::compile::contains_import_at_rule;
use crate::extract::semantic_recipe_classes;
use crate::plugin::plugin_style_fingerprint;

#[test]
fn plugin_styles_compile_per_package_with_recipes() {
    let root = std::env::temp_dir().join(format!("tiktools-plugin-styles-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("ui.html"),
        r#"<div class="flex items-center plugin-card"></div>"#,
    )
    .unwrap();
    fs::write(
        root.join("recipes.css"),
        ".plugin-card { @apply flex p-4; }",
    )
    .unwrap();

    let input = PluginStyleInput {
        plugin_id: "demo".to_owned(),
        sources: vec![root.clone()],
        recipes: Some(root.join("recipes.css")),
        scope: None,
    };
    let build = compile_plugin_styles(&input).expect("plugin styles compile");

    assert!(
        build.css.contains(".plugin-card{display:flex;"),
        "{}",
        build.css
    );
    assert!(!build.fingerprint.is_empty());
    // the fingerprint is stable across recomputation
    assert_eq!(build.fingerprint, plugin_style_fingerprint(&input).unwrap());

    fs::remove_dir_all(&root).ok();
}

#[test]
fn scoped_plugin_styles_confine_rules_to_the_plugin_subtree() {
    let root = std::env::temp_dir().join(format!("tiktools-plugin-scoped-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("ui.html"),
        r#"<div class="flex plugin-card"></div>"#,
    )
    .unwrap();
    fs::write(root.join("recipes.css"), ".plugin-card { @apply p-4; }").unwrap();

    let input = PluginStyleInput {
        plugin_id: "demo".to_owned(),
        sources: vec![root.clone()],
        recipes: Some(root.join("recipes.css")),
        scope: Some("[data-plugin-scope=\"demo\"]".to_owned()),
    };
    let build = compile_plugin_styles(&input).expect("scoped plugin styles compile");

    assert!(
        build.css.contains("[data-plugin-scope=\"demo\"] .flex"),
        "{}",
        build.css
    );
    assert!(
        build
            .css
            .contains("[data-plugin-scope=\"demo\"] .plugin-card"),
        "{}",
        build.css
    );

    // the scope participates in the cache fingerprint
    let unscoped = PluginStyleInput {
        scope: None,
        ..input.clone()
    };
    assert_ne!(
        build.fingerprint,
        plugin_style_fingerprint(&unscoped).unwrap()
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn host_scoped_plugin_styles_reject_resource_loading() {
    let root = std::env::temp_dir().join(format!("tiktools-plugin-css-url-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("ui.html"), r#"<div class="flex"></div>"#).unwrap();
    fs::write(
        root.join("recipes.css"),
        ".hero { background-image: url('https://evil.example/track.png'); }",
    )
    .unwrap();
    let input = PluginStyleInput {
        plugin_id: "demo".to_owned(),
        sources: vec![root.clone()],
        recipes: Some(root.join("recipes.css")),
        scope: Some("[data-plugin-scope=\"demo\"]".to_owned()),
    };

    let error = compile_plugin_styles(&input).unwrap_err();

    assert!(
        error.to_string().contains("cannot load external resources"),
        "{error}"
    );
    fs::remove_dir_all(&root).ok();
}

#[test]
fn host_scoped_plugin_styles_reject_document_global_keyframes() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-plugin-css-keyframes-{}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("ui.html"), r#"<div class="flex"></div>"#).unwrap();
    fs::write(
        root.join("recipes.css"),
        "@keyframes spin { to { transform: rotate(1turn); } }",
    )
    .unwrap();
    let input = PluginStyleInput {
        plugin_id: "demo".to_owned(),
        sources: vec![root.clone()],
        recipes: Some(root.join("recipes.css")),
        scope: Some("[data-plugin-scope=\"demo\"]".to_owned()),
    };

    let error = compile_plugin_styles(&input).unwrap_err();

    assert!(error.to_string().contains("document-global CSS"), "{error}");
    fs::remove_dir_all(&root).ok();
}

#[test]
fn plugin_styles_reject_missing_sources() {
    let input = PluginStyleInput {
        plugin_id: "missing".to_owned(),
        sources: vec![PathBuf::from("/nonexistent-plugin-source")],
        recipes: None,
        scope: None,
    };

    assert!(compile_plugin_styles(&input).is_err());
}

#[test]
fn plugin_style_fingerprint_changes_with_content() {
    let root = std::env::temp_dir().join(format!("tiktools-plugin-fp-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("ui.html"), r#"<div class="flex"></div>"#).unwrap();
    let input = PluginStyleInput {
        plugin_id: "fp".to_owned(),
        sources: vec![root.clone()],
        recipes: None,
        scope: None,
    };
    let before = plugin_style_fingerprint(&input).unwrap();
    fs::write(root.join("ui.html"), r#"<div class="flex p-4"></div>"#).unwrap();
    let after = plugin_style_fingerprint(&input).unwrap();

    assert_ne!(before, after);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn compiles_utility_candidates_from_vue_and_typescript_sources() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("Widget.vue"),
        r#"<div class="flex items-center gap-2 p-4"></div>"#,
    )
    .unwrap();
    fs::write(
        root.join("tour.ts"),
        r#"const TOUR_CLASSES = 'absolute rounded-lg shadow-lg'; const value = data?.items[0];"#,
    )
    .unwrap();

    let build = compile_inputs(std::slice::from_ref(&root)).unwrap();

    assert!(build.css.contains(".flex{display:flex;}"));
    assert!(build.css.contains(".p-4{padding:1rem;}"));
    assert!(build.css.contains(".rounded-lg{border-radius:0.5rem;}"));
    assert_eq!(build.sources, 2);
    assert!(build.diagnostics.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn post_stylesheets_are_emitted_after_generated_utilities_in_order() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-order-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("View.svelte");
    fs::write(&source, r#"<div class="flex"></div>"#).unwrap();
    let pre = root.join("pre.css");
    let first = root.join("first.css");
    let second = root.join("second.css");
    fs::write(&pre, ".recipe { display: grid; }").unwrap();
    fs::write(&first, "button { cursor: pointer; }").unwrap();
    fs::write(&second, ".settings-shell { color: red; }").unwrap();

    let build = compile_inputs_with_stylesheets(
        std::slice::from_ref(&source),
        Some(&pre),
        &[first, second],
    )
    .unwrap();

    let recipe = build.css.find(".recipe").unwrap();
    let utility = build.css.find(".flex{display:flex;}").unwrap();
    let base = build.css.find("button").unwrap();
    let settings = build.css.find(".settings-shell").unwrap();
    assert!(recipe < utility);
    assert!(utility < base);
    assert!(base < settings);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authored_stylesheet_line_endings_are_deterministic() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-crlf-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("View.svelte");
    let pre = root.join("pre.css");
    let post = root.join("post.css");
    fs::write(&source, r#"<div class="flex"></div>"#).unwrap();
    fs::write(&pre, ".recipe {\r\n  display: grid;\r\n}\r\n").unwrap();
    fs::write(&post, "button {\r\n  cursor: pointer;\r\n}\r\n").unwrap();

    let build = compile_inputs_with_stylesheets(std::slice::from_ref(&source), Some(&pre), &[post])
        .unwrap();

    assert!(!build.css.contains('\r'));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn recipe_detection_ignores_comments_and_functional_pseudos() {
    let classes = semantic_recipe_classes(
        "/* .flex */ .ui-real { display: grid; } .box:not(.flex) { color: red; }",
    );

    assert!(classes.contains("ui-real"));
    assert!(classes.contains("box"));
    assert!(!classes.contains("flex"));
    assert!(semantic_recipe_classes(".parent .flex { color: red; }").contains("flex"));
    assert!(!semantic_recipe_classes(".parent { content: '/* .flex */'; }").contains("flex"));
}

#[test]
fn mixed_svelte_class_attributes_keep_static_tokens() {
    let candidates = extract_static_candidates(
        r#"<div class="flex {extra} p-2"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex", "p-2"]);
}

#[test]
fn import_detection_ignores_strings_and_is_case_insensitive() {
    assert!(!contains_import_at_rule(r#"x { content: '@import'; }"#));
    assert!(contains_import_at_rule("@IMPORT 'theme.css';"));
}

#[test]
fn recipe_detection_handles_escaped_backslashes_in_strings() {
    let classes = semantic_recipe_classes(".a { content: '\\\\'; } .ui-real { display: grid; }");

    assert!(classes.contains("ui-real"));
}

#[test]
fn mixed_svelte_expressions_ignore_braces_inside_strings() {
    let candidates = extract_static_candidates(
        r#"<div class="{label('{')} flex"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex"]);
}

#[test]
fn mixed_svelte_expressions_ignore_regex_literals() {
    let candidates = extract_static_candidates(
        r#"<div class="{/'/ .test(value)} flex"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex"]);
}

#[test]
fn mixed_svelte_expressions_handle_regex_starting_with_equals() {
    let candidates = extract_static_candidates(
        r#"<div class="{/=/ .test(value)} flex"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex"]);
}

#[test]
fn mixed_svelte_expressions_do_not_confuse_non_null_division_with_regex() {
    let candidates = extract_static_candidates(
        r#"<div class="{rowCount! / 2 > 1 ? wide : narrow} flex"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex"]);
}

#[test]
fn post_stylesheet_imports_are_rejected() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-import-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("View.svelte");
    let post = root.join("post.css");
    fs::write(&source, r#"<div class="flex"></div>"#).unwrap();
    fs::write(
        &post,
        "@import url('theme.css');
button { cursor: pointer; }",
    )
    .unwrap();

    let error =
        compile_inputs_with_stylesheets(std::slice::from_ref(&source), None, &[post]).unwrap_err();

    assert!(error.to_string().contains("cannot use @import"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn static_extraction_ignores_typescript_control_flow() {
    let candidates = extract_static_candidates(
        "const value = data?.items[0]; const LABEL_CLASSES = 'flex p-2';",
        StaticExtractionMode::ConstantsOnly,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex", "p-2"]);
}

#[test]
fn vue_binding_object_keys_are_static_candidates() {
    let candidates = extract_static_candidates(
        r#"<div :class="{ 'text-red-500 flex': active, 'p-2': selected }"></div>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["text-red-500", "flex", "p-2"]);
}

#[test]
fn svelte_class_directives_are_static_candidates() {
    let candidates = extract_static_candidates(
        r#"<dialog class="flex" class:z-24={nonModal}></dialog>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex", "z-24"]);
}

#[test]
fn dynamic_svelte_class_attributes_are_left_to_constants() {
    let candidates = extract_static_candidates(
        r#"<script>const MODAL_CLASSES = 'flex p-2';</script><dialog class={`${MODAL_CLASSES}`} class:z-24={nonModal}></dialog>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["z-24", "flex", "p-2"]);
}

#[test]
fn semantic_recipe_classes_are_not_utility_candidates() {
    let candidates = extract_static_candidates(
        r#"<button class="ui-action-row flex"></button>"#,
        StaticExtractionMode::ClassAttributesAndConstants,
    );

    let raws = candidates
        .iter()
        .map(CandidateInput::raw)
        .collect::<Vec<_>>();
    assert_eq!(raws, ["flex"]);
}

#[test]
fn authored_apply_recipes_are_prepended_to_generated_utilities() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-apply-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("Component.svelte");
    let recipes = root.join("recipes.css");
    fs::write(&source, r#"<button class="ui-action-row flex"></button>"#).unwrap();
    fs::write(
        &recipes,
        ".ui-action-row { @apply flex justify-end gap-2; }",
    )
    .unwrap();

    let build =
        compile_inputs_with_stylesheet(std::slice::from_ref(&source), Some(recipes.as_path()))
            .unwrap();

    assert!(build.css.starts_with(".ui-action-row{display:flex;"));
    assert!(build.css.contains("justify-content:flex-end"));
    assert!(build.css.contains(".flex{display:flex;}"));
    assert!(build.diagnostics.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authored_recipe_names_are_not_scanned_as_utilities() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-names-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("Component.svelte");
    let recipes = root.join("recipes.css");
    fs::write(&source, r#"<span class="hidden-label flex"></span>"#).unwrap();
    fs::write(&recipes, ".hidden-label { @apply hidden; }").unwrap();

    let build =
        compile_inputs_with_stylesheet(std::slice::from_ref(&source), Some(recipes.as_path()))
            .unwrap();

    assert!(build.css.contains(".hidden-label{display:none;}"));
    assert!(build.diagnostics.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn excluded_subtrees_are_not_scanned() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-utilitycss-exclude-{}",
        std::process::id()
    ));
    let included = root.join("included");
    let excluded = root.join("excluded");
    fs::create_dir_all(&included).unwrap();
    fs::create_dir_all(&excluded).unwrap();
    fs::write(included.join("Included.vue"), r#"<div class="flex"></div>"#).unwrap();
    fs::write(excluded.join("Excluded.vue"), r#"<div class="grid"></div>"#).unwrap();

    let build = compile_inputs_with_stylesheets_and_excludes(
        std::slice::from_ref(&root),
        None,
        &[],
        std::slice::from_ref(&excluded),
    )
    .unwrap();

    assert!(build.css.contains(".flex{display:flex;}"), "{}", build.css);
    assert!(!build.css.contains(".grid{"), "{}", build.css);
    assert_eq!(build.sources, 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_exclude_paths_are_errors() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-utilitycss-exclude-missing-{}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("View.vue"), r#"<div class="flex"></div>"#).unwrap();

    let error = compile_inputs_with_stylesheets_and_excludes(
        std::slice::from_ref(&root),
        None,
        &[],
        &[root.join("does-not-exist")],
    )
    .unwrap_err();

    assert!(
        error.to_string().contains("exclude path does not exist"),
        "{error}"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_apply_utilities_are_fatal_diagnostics() {
    let root =
        std::env::temp_dir().join(format!("tiktools-utilitycss-error-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("Component.svelte");
    let recipes = root.join("recipes.css");
    fs::write(&source, r#"<button class="flex"></button>"#).unwrap();
    fs::write(&recipes, ".broken { @apply definitely-not-a-utility; }").unwrap();

    let error =
        compile_inputs_with_stylesheet(std::slice::from_ref(&source), Some(recipes.as_path()))
            .unwrap_err();

    assert!(error.to_string().contains("apply.unknown-utility"));
    fs::remove_dir_all(root).unwrap();
}
