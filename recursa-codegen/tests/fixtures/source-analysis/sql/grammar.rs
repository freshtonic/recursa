//! Source-analysis fixture for the flat SQL-shaped LL(2) grammar.
//!
//! Rust 2024 source derived from `recursa-spike` revision
//! `b410d2f123cd7510a8a40e9e5b971936a2fd8463`, specifically
//! `src/descriptions/sql.rs` and `src/grammars/sql.rs`. The authoritative
//! shape is the spike's flat 12-variant `Statement`, not its earlier nested
//! shared-prefix explanation.

recursa::grammar! {
    module = crate::sql,
    keyword_matching = sensitive,
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    keywords {
        CREATE => "CREATE",
        TABLE => "TABLE",
        VIEW => "VIEW",
        INDEX => "INDEX",
        SCHEMA => "SCHEMA",
        FUNCTION => "FUNCTION",
        PROCEDURE => "PROCEDURE",
        DROP => "DROP",
    }
}

recursa::ast_node! {

    pub enum Statement {
        CreateTable(CreateTable),
        CreateView(CreateView),
        CreateIndex(CreateIndex),
        CreateSchema(CreateSchema),
        CreateFunction(CreateFunction),
        CreateProcedure(CreateProcedure),
        DropTable(DropTable),
        DropView(DropView),
        DropIndex(DropIndex),
        DropSchema(DropSchema),
        DropFunction(DropFunction),
        DropProcedure(DropProcedure),
    }
}

recursa::ast_node! {

    #[prefix(CREATE TABLE)]
    pub struct CreateTable {
        #[lex(pattern = r"[a-zA-Z_][a-zA-Z0-9_]*")]
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(CREATE VIEW)]
    pub struct CreateView {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(CREATE INDEX)]
    pub struct CreateIndex {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(CREATE SCHEMA)]
    pub struct CreateSchema {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(CREATE FUNCTION)]
    pub struct CreateFunction {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(CREATE PROCEDURE)]
    pub struct CreateProcedure {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP TABLE)]
    pub struct DropTable {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP VIEW)]
    pub struct DropView {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP INDEX)]
    pub struct DropIndex {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP SCHEMA)]
    pub struct DropSchema {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP FUNCTION)]
    pub struct DropFunction {
        pub rest: Rest,
    }
}

recursa::ast_node! {

    #[prefix(DROP PROCEDURE)]
    pub struct DropProcedure {
        pub rest: Rest,
    }
}
