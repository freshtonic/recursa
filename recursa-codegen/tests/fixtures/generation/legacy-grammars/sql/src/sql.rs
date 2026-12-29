//! Runtime form of the frozen M3 SQL grammar from recursa-spike b410d2f.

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
