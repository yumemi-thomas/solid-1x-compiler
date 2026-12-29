// Integration tests link the rlib, whose Node-API registration constructors
// have no host to resolve against.
#![cfg(not(feature = "node"))]

//! Regressions found by running a large Solid 1.9 application's render tests
//! against this compiler. Both produced output that compiled and ran, but
//! rendered differently from the Babel compiler's.

use dom_expressions_compiler::{compile, CompileOptions};

fn options() -> CompileOptions {
    CompileOptions {
        module_name: "r-dom".into(),
        filename: Some("regression.tsx".into()),
        built_ins: vec!["For".into(), "Show".into()],
        ..CompileOptions::default()
    }
}

fn compiled(source: &str) -> String {
    compile(source, &options()).expect("the source compiles").code
}

fn compiled_with_custom_element_context(source: &str) -> String {
    let options = CompileOptions { context_to_custom_elements: true, ..options() };
    compile(source, &options).expect("the source compiles").code
}

/// Two dynamic children in front of one static node share that node as their
/// insert marker. The marker has to be the node captured before any insert
/// runs: re-walking `parent.firstChild` for the second insert finds the first
/// insert's node and puts the second child in front of the first.
#[test]
fn insert_marker_is_the_cached_node_not_a_fresh_walk() {
    let code = compiled("const view = <div>{a()}{b()}<b>x</b></div>;");
    assert!(
        !code.contains(".firstChild)") && !code.contains(".nextSibling)"),
        "an insert marker re-walks the DOM:\n{code}"
    );
    assert_eq!(
        code.matches(", _el$2)").count(),
        2,
        "both inserts take the static node's own id as marker:\n{code}"
    );

    let code = compiled("const view = <div><i>y</i>{a()}{b()}<b>x</b>{c()}</div>;");
    assert!(
        !code.contains(".firstChild)") && !code.contains(".nextSibling)"),
        "an insert marker re-walks the DOM:\n{code}"
    );
}

/// Babel strips `as` and non-null wrappers before classifying a ref, on
/// components as on native elements. A wrapped ref used to be dropped from
/// the component's props.
#[test]
fn component_ref_survives_typescript_wrappers() {
    for source in [
        "let el; const view = <Comp ref={el as any} />;",
        "let el; const view = <Comp ref={el!} />;",
        "const setRef = (node) => {}; const view = <Comp ref={setRef as any} />;",
    ] {
        let code = compiled(source);
        assert!(code.contains("ref"), "the ref prop is dropped for `{source}`:\n{code}");
    }
}

/// Babel assigns `_$owner` to every custom element under
/// `contextToCustomElements`. One with no dynamic binding used to be folded
/// into its parent's static markup and got no owner.
#[test]
fn static_custom_element_receives_its_owner() {
    let code = compiled_with_custom_element_context(
        "const view = <div><my-button variant=\"a\">One</my-button><p><my-icon name=\"x\"></my-icon></p></div>;",
    );
    assert_eq!(code.matches("._$owner = ").count(), 2, "{code}");
}

/// Babel sets a dynamic `value` or `checked` in an effect of its own, on any
/// tag, so the property is written again whenever its expression re-runs.
/// Grouped with other bindings it is skipped while the computed value is equal.
#[test]
fn value_and_checked_get_their_own_effect_on_any_tag() {
    for source in [
        "const view = <my-switch checked={on()} disabled={busy()} />;",
        "const view = <my-input value={text()} disabled={busy()} />;",
        "const view = <input checked={on()} disabled={busy()} />;",
    ] {
        let code = compiled_with_custom_element_context(source);
        assert_eq!(code.matches("_$effect(").count(), 2, "`{source}`:\n{code}");
    }
}
