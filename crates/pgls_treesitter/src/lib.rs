/// The grammar, kept for the life of the program so node kind names are `&'static str`.
pub static LANGUAGE: std::sync::LazyLock<tree_sitter::Language> =
    std::sync::LazyLock::new(|| pgls_treesitter_grammar::LANGUAGE.into());

/// The grammar's own copy of a field name.
pub fn field_name(name: &str) -> Option<&'static str> {
    let count = u16::try_from(LANGUAGE.field_count()).unwrap_or(u16::MAX);
    (1..=count).find_map(|id| {
        LANGUAGE
            .field_name_for_id(id)
            .filter(|field| *field == name)
    })
}

/// The kind name of a symbol of the grammar.
pub fn kind_name(id: u16) -> &'static str {
    LANGUAGE.node_kind_for_id(id).unwrap_or("")
}

pub mod context;
pub mod helper;
pub mod queries;

pub use context::*;
pub use helper::*;
pub use queries::*;
