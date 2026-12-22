//! This crate provides Kotlin language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! use tree_sitter::Parser;
//!
//! let code = r#"
//! class Test {
//!     fun double(x: Int): Int {
//!         return x * 2
//!     }
//! }
//! "#;
//! let mut parser = Parser::new();
//! let language = tree_sitter_kotlin::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Kotlin grammar");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_kotlin() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_kotlin) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// The syntax highlighting query for this language.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Kotlin parser");
    }

    #[test]
    fn primary_constructor_keyword_is_visible_only_when_written() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&super::LANGUAGE.into()).unwrap();
        for (source, explicit) in [
            ("class A constructor()", true),
            ("class B @Inject private constructor(val x: X)", true),
            ("class C\nconstructor(x: Int)", true),
            ("class D /* constructor */ (val x: X)", false),
        ] {
            let tree = parser.parse(source, None).unwrap();
            let root = tree.root_node();
            assert!(!root.has_error(), "{source}: {}", root.to_sexp());
            let class = root.named_child(0).unwrap();
            let primary = class
                .named_children(&mut class.walk())
                .find(|child| child.kind() == "primary_constructor")
                .unwrap();
            let keywords: Vec<_> = primary
                .children(&mut primary.walk())
                .filter(|child| child.kind() == "constructor")
                .collect();
            assert_eq!(keywords.len(), usize::from(explicit), "{source}");
            if let Some(keyword) = keywords.first() {
                assert!(!keyword.is_named());
                assert_eq!(&source[keyword.byte_range()], "constructor");
            }
        }
    }
}
