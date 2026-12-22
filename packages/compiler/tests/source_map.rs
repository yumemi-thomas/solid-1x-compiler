//! Source map coverage of the positions that tools read from the output:
//! coverage remapping drops a function or a statement whose end has no mapping.
#![cfg(not(feature = "node"))]

use dom_expressions_compiler::{compile, CompileOptions, Generate};

const SOURCE: &str = "export function view(props) {
  const handlers = {
    run: () => {
      props.run();
    },
  };
  if (props.show) {
    return <button onClick={() => {
      handlers.run();
    }}>{props.label}</button>;
  }
  return null;
}
export class Store {
  read() {
    return 1;
  }
}
";

/// The text of the source line that each `}` at the start of an output line
/// maps to, from the mapped column on. `None` when the brace has no mapping.
fn mapped_closing_braces(generate: Generate) -> Vec<Option<&'static str>> {
    let output = compile(
        SOURCE,
        &CompileOptions {
            generate,
            source_map: true,
            ..CompileOptions::default()
        },
    )
    .expect("compile");
    let json = output.source_map.expect("source map");
    let map = oxc_sourcemap::SourceMap::from_json_string(&json).expect("valid source map");
    let lines: Vec<&'static str> = SOURCE.lines().collect();
    let braces = output
        .code
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with('}'))
        .map(|(number, line)| {
            let column = line.len() - line.trim_start().len();
            map.get_tokens()
                .find(|token| {
                    token.get_dst_line() as usize == number
                        && token.get_dst_col() as usize == column
                })
                .map(|token| &lines[token.get_src_line() as usize][token.get_src_col() as usize..])
        })
        .collect();
    braces
}

#[test]
fn closing_braces_map_to_the_source_brace() {
    for generate in [Generate::Dom, Generate::Ssr, Generate::Universal] {
        let braces = mapped_closing_braces(generate);
        assert!(
            !braces.is_empty(),
            "{generate:?}: the output has no closing brace"
        );
        // A brace that the compiler generated has no source position. Every
        // brace of the source functions, blocks, objects and classes has one.
        let mapped: Vec<&str> = braces.iter().copied().flatten().collect();
        assert!(
            mapped.iter().all(|text| text.starts_with('}')),
            "{generate:?}: {mapped:?}"
        );
        // The server output has no click handler, so it has one brace less.
        assert!(mapped.len() >= 5, "{generate:?}: {braces:?}");
    }
}
