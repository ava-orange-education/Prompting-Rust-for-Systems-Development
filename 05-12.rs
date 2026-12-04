// Compiles: proper usage
let query = QueryBuilder::new("users")
    .select(vec!["id".to_string(), "name".to_string()])
    .where_clause("age > 18")
    .execute()?;

// Does not compile: cannot call execute() without select()
let query = QueryBuilder::new("users")
    .where_clause("age > 18")
    .execute()?;  // Error: no method `execute` for QueryBuilder<NoSelect>
