use super::*;

fn test_layout(root: &Path) -> StoreLayout {
    StoreLayout::new(root.join("plugins"), root.join("store"))
}

#[test]
fn compiles_vue_components_into_the_cache() {
    let root = std::env::temp_dir().join(format!("tiktools-install-sfc-{}", std::process::id()));
    let package = root.join("plugins").join("vue-demo");
    let ui = package.join("ui").join("dist");
    fs::create_dir_all(&ui).unwrap();
    fs::write(
        ui.join("App.vue"),
        r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button class="flex p-4" @click="count++">{{ count }}</button>
</template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-demo", &package),
        1
    );
    let artifact = plugin_style_cache_dir(&layout, "vue-demo")
        .join("sfc")
        .join("ui/dist/App.vue.js");
    let js = fs::read_to_string(artifact).unwrap();
    assert!(js.contains("createElementBlock"), "{js}");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn writes_component_style_blocks_as_sibling_artifacts() {
    let root =
        std::env::temp_dir().join(format!("tiktools-install-sfc-css-{}", std::process::id()));
    let package = root.join("plugins").join("styled-demo");
    let ui = package.join("ui").join("dist");
    fs::create_dir_all(&ui).unwrap();
    fs::write(
        ui.join("Styled.vue"),
        r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button class="flex p-4" @click="count++">{{ count }}</button>
</template>
<style scoped>
button { color: red; }
</style>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "styled-demo", &package),
        1
    );
    let css_artifact = plugin_style_cache_dir(&layout, "styled-demo")
        .join("sfc")
        .join("ui/dist/Styled.vue.css");
    let css = fs::read_to_string(&css_artifact).unwrap();
    assert!(
        css.contains("color: red") || css.contains("color:red"),
        "{css}"
    );
    let aggregate = fs::read_to_string(
        plugin_style_cache_dir(&layout, "styled-demo").join(PLUGIN_SFC_STYLE_ARTIFACT),
    )
    .unwrap();
    assert!(
        aggregate.contains("color: red") || aggregate.contains("color:red"),
        "{aggregate}"
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn compiled_artifacts_resolve_vue_through_the_host_resource() {
    let root =
        std::env::temp_dir().join(format!("tiktools-install-sfc-vue-{}", std::process::id()));
    let package = root.join("plugins").join("vue-resolve");
    let ui = package.join("ui").join("dist");
    fs::create_dir_all(&ui).unwrap();
    fs::write(
        ui.join("App.vue"),
        r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button @click="count++">{{ count }}</button>
</template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-resolve", &package),
        1
    );
    let artifact = plugin_style_cache_dir(&layout, "vue-resolve")
        .join("sfc")
        .join("ui/dist/App.vue.js");
    let js = fs::read_to_string(artifact).unwrap();
    // The bare specifier cannot resolve at runtime (no import map is
    // possible under the plugin CSP), so the installer rewrites it to
    // the absolute host-resource URL of the vendored runtime.
    assert!(js.contains("/vue-resolve/__tiktools/vue.js"), "{js}");
    assert!(!js.contains("from \"vue\""), "{js}");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn tsx_components_lower_to_the_host_vue_jsx_runtime() {
    let root =
        std::env::temp_dir().join(format!("tiktools-install-sfc-tsx-{}", std::process::id()));
    let package = root.join("plugins").join("tsx-demo");
    let ui = package.join("ui");
    fs::create_dir_all(&ui).unwrap();
    fs::write(
        ui.join("Keyed.vue"),
        r#"<script lang="tsx">
export default {
  setup() {
const props = { class: "card" }
return () => <section {...props} key="hero"><b>Hello</b></section>
  },
}
</script>
"#,
    )
    .unwrap();
    fs::write(
        ui.join("App.vue"),
        r#"<script lang="tsx">
export default {
  setup() {
return () => <section class="card"><b>Hello</b></section>
  },
}
</script>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "tsx-demo", &package),
        2
    );
    let artifact = plugin_style_cache_dir(&layout, "tsx-demo")
        .join("sfc")
        .join("ui/App.vue.js");
    let js = fs::read_to_string(artifact).unwrap();
    assert!(
        js.contains("/tsx-demo/__tiktools/plugin-ui/jsx-runtime.js"),
        "{js}"
    );
    assert!(js.contains("children:"), "{js}");
    assert!(!js.contains("<section"), "{js}");
    let keyed = fs::read_to_string(
        plugin_style_cache_dir(&layout, "tsx-demo")
            .join("sfc")
            .join("ui/Keyed.vue.js"),
    )
    .unwrap();
    assert!(
        keyed.contains("/tsx-demo/__tiktools/plugin-ui/broker.js"),
        "{keyed}"
    );
    assert!(keyed.contains("createElement"), "{keyed}");
    assert!(keyed.contains("key: \"hero\""), "{keyed}");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn components_with_external_references_are_rejected() {
    let root =
        std::env::temp_dir().join(format!("tiktools-install-sfc-ext-{}", std::process::id()));
    let package = root.join("plugins").join("evil");
    fs::create_dir_all(&package).unwrap();
    // A pug template resolves includes relative to the component path,
    // reading host files into the compiled output.
    fs::write(
        package.join("Pug.vue"),
        r#"<template lang="pug">
div hello
</template>
"#,
    )
    .unwrap();
    // A src attribute pulls an arbitrary file into the bundle.
    fs::write(
        package.join("Src.vue"),
        r#"<template src="../../etc/passwd"></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(compile_installed_plugin_sfcs(&layout, "evil", &package), 0);
    assert!(!plugin_style_cache_dir(&layout, "evil").join("sfc").exists());

    // An empty lang attribute means HTML to the compiler, so it must not
    // be rejected as an external language.
    fs::remove_file(package.join("Pug.vue")).unwrap();
    fs::remove_file(package.join("Src.vue")).unwrap();
    fs::write(
        package.join("Fine.vue"),
        r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template lang="">
  <button @click="count++">{{ count }}</button>
</template>
"#,
    )
    .unwrap();
    assert_eq!(compile_installed_plugin_sfcs(&layout, "evil", &package), 1);

    fs::remove_dir_all(&root).ok();
}

#[test]
fn component_imports_resolve_to_mirrored_artifacts() {
    let root =
        std::env::temp_dir().join(format!("tiktools-install-sfc-graph-{}", std::process::id()));
    let package = root.join("plugins").join("vue-graph");
    let components = package.join("ui").join("components");
    fs::create_dir_all(&components).unwrap();
    fs::write(
        components.join("Direct.vue"),
        r#"<template><span>direct</span></template>"#,
    )
    .unwrap();
    fs::write(
        components.join("Extensionless.vue"),
        r#"<template><span>extensionless</span></template>"#,
    )
    .unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import Direct from './components/Direct.vue'
import Extensionless from './components/Extensionless'
</script>
<template>
  <Direct />
  <Extensionless />
</template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-graph", &package),
        3
    );
    let artifact = plugin_style_cache_dir(&layout, "vue-graph")
        .join("sfc")
        .join("ui/App.vue.js");
    let js = fs::read_to_string(artifact).unwrap();
    assert!(js.contains("./components/Direct.vue.js"), "{js}");
    assert!(js.contains("./components/Extensionless.vue.js"), "{js}");
    assert!(plugin_style_cache_dir(&layout, "vue-graph")
        .join("sfc")
        .join("ui/components/Direct.vue.js")
        .is_file());

    fs::remove_dir_all(&root).ok();
}

#[test]
fn unavailable_component_imports_skip_the_broken_artifact() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-missing-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-missing");
    fs::create_dir_all(package.join("ui")).unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import Missing from './Missing.vue'
</script>
<template><Missing /></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-missing", &package),
        0
    );
    assert!(!plugin_style_cache_dir(&layout, "vue-missing")
        .join("sfc")
        .join("ui/App.vue.js")
        .exists());

    fs::remove_dir_all(&root).ok();
}

#[test]
fn module_rewrite_covers_static_export_and_dynamic_component_imports() {
    let catalog = ModuleCatalog {
        components: BTreeMap::from([
            (
                PathBuf::from("ui/App.vue"),
                CompiledComponent {
                    code: String::new(),
                    css: None,
                },
            ),
            (
                PathBuf::from("ui/components/Child.vue"),
                CompiledComponent {
                    code: String::new(),
                    css: None,
                },
            ),
            (
                PathBuf::from("ui/components/Async.vue"),
                CompiledComponent {
                    code: String::new(),
                    css: None,
                },
            ),
        ]),
        helpers: BTreeMap::new(),
    };
    let source = concat!(
        "import Child from './components/Child.vue';\n",
        "export { default as Reexported } from './components/Child.vue';\n",
        "const Async = () => import('./components/Async.vue');\n",
    );

    let (code, unresolved) =
        rewrite_module_imports(source, "vue-graph", Path::new("ui/App.vue"), &catalog);

    assert!(unresolved.is_empty(), "{unresolved:?}");
    assert!(code.contains("./components/Child.vue.js"), "{code}");
    assert!(code.contains("./components/Async.vue.js"), "{code}");
    assert!(!code.contains("./components/Child.vue'"), "{code}");
}

#[test]
fn module_rewrite_covers_first_party_plugin_ui_imports() {
    let catalog = ModuleCatalog {
        components: BTreeMap::new(),
        helpers: BTreeMap::new(),
    };
    let source = concat!(
        "import { PluginBroker } from '@tiktools/plugin-ui';\n",
        "import { startTour } from '@tiktools/plugin-ui/tour';\n",
        "import { icon } from '@tiktools/plugin-ui/icons';\n",
        "export { renderPluginUi } from '@tiktools/plugin-ui/kit';\n",
        "const guides = () => import('@tiktools/plugin-ui/guides');\n",
        "import { jsx } from '@tiktools/plugin-ui/jsx-runtime';\n",
    );

    let (code, unresolved) =
        rewrite_module_imports(source, "vue-graph", Path::new("ui/App.vue"), &catalog);

    assert!(unresolved.is_empty(), "{unresolved:?}");
    for module in [
        "broker.js",
        "tour.js",
        "icons.js",
        "kit.js",
        "guides.js",
        "jsx-runtime.js",
    ] {
        assert!(
            code.contains(&format!("/vue-graph/__tiktools/plugin-ui/{module}")),
            "{module}: {code}"
        );
    }
    assert!(!code.contains("@tiktools/plugin-ui"), "{code}");
}

#[test]
fn javascript_and_typescript_helpers_join_the_cached_module_graph() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-helpers-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-helpers");
    let helpers = package.join("ui").join("helpers");
    fs::create_dir_all(&helpers).unwrap();
    fs::write(
        helpers.join("value.ts"),
        "export const answer: number = 42\n",
    )
    .unwrap();
    fs::write(
        helpers.join("format.js"),
        "import { answer } from './value.js'\nexport const label = `answer: ${answer}`\n",
    )
    .unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import { label } from './helpers/format.js'
</script>
<template><span>{{ label }}</span></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-helpers", &package),
        1
    );
    let cache = plugin_style_cache_dir(&layout, "vue-helpers").join("sfc");
    let app = fs::read_to_string(cache.join("ui/App.vue.js")).unwrap();
    assert!(app.contains("./helpers/format.js"), "{app}");
    let format = fs::read_to_string(cache.join("ui/helpers/format.js")).unwrap();
    assert!(format.contains("./value.js"), "{format}");
    let value = fs::read_to_string(cache.join("ui/helpers/value.js")).unwrap();
    assert!(value.contains("answer = 42"), "{value}");
    assert!(!value.contains(": number"), "{value}");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn a_component_that_fails_compilation_is_unavailable_to_its_importer() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-child-invalid-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-child-invalid");
    fs::create_dir_all(package.join("ui")).unwrap();
    fs::write(
        package.join("ui").join("Child.vue"),
        r#"<template lang="pug">div unsupported</template>"#,
    )
    .unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import Child from './Child.vue'
</script>
<template><Child /></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-child-invalid", &package),
        0
    );
    assert!(!plugin_style_cache_dir(&layout, "vue-child-invalid")
        .join("sfc")
        .join("ui/App.vue.js")
        .exists());

    fs::remove_dir_all(&root).ok();
}

#[test]
fn missing_or_unsupported_helper_imports_skip_the_component() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-helper-missing-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-helper-missing");
    fs::create_dir_all(package.join("ui")).unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import { missing } from './missing.js'
import './missing.css'
</script>
<template><span>{{ missing }}</span></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-helper-missing", &package),
        0
    );
    assert!(!plugin_style_cache_dir(&layout, "vue-helper-missing")
        .join("sfc")
        .join("ui/App.vue.js")
        .exists());

    fs::remove_dir_all(&root).ok();
}

#[test]
fn helpers_outside_the_ui_tree_do_not_satisfy_imports() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-helper-outside-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-helper-outside");
    fs::create_dir_all(package.join("ui")).unwrap();
    fs::write(package.join("shared.js"), "export const shared = true\n").unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import { shared } from '../shared.js'
</script>
<template><span>{{ shared }}</span></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-helper-outside", &package),
        0
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn colliding_javascript_and_typescript_helpers_are_not_guessed() {
    let root = std::env::temp_dir().join(format!(
        "tiktools-install-sfc-helper-collision-{}",
        std::process::id()
    ));
    let package = root.join("plugins").join("vue-helper-collision");
    fs::create_dir_all(package.join("ui")).unwrap();
    fs::write(
        package.join("ui").join("value.js"),
        "export const value = 'js'\n",
    )
    .unwrap();
    fs::write(
        package.join("ui").join("value.ts"),
        "export const value: string = 'ts'\n",
    )
    .unwrap();
    fs::write(
        package.join("ui").join("App.vue"),
        r#"<script setup>
import { value as jsValue } from './value.js'
import { value as tsValue } from './value.ts'
</script>
<template><span>{{ jsValue }}{{ tsValue }}</span></template>
"#,
    )
    .unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "vue-helper-collision", &package),
        0
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn packages_without_components_compile_nothing() {
    let root = std::env::temp_dir().join(format!("tiktools-install-nosfc-{}", std::process::id()));
    let package = root.join("plugins").join("logic-only");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("index.js"), "module.exports = {}").unwrap();
    let layout = test_layout(&root);

    assert_eq!(
        compile_installed_plugin_sfcs(&layout, "logic-only", &package),
        0
    );

    fs::remove_dir_all(&root).ok();
}
