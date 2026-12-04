use std::marker::PhantomData;

struct NoSelect;
struct HasSelect;

struct QueryBuilder<State> {
    table: String,
    columns: Option<Vec<String>>,
    conditions: Vec<String>,
    _state: PhantomData<State>,
}

impl QueryBuilder<NoSelect> {
    fn new(table: impl Into<String>) -> Self {
        QueryBuilder {
            table: table.into(),
            columns: None,
            conditions: Vec::new(),
            _state: PhantomData,
        }
    }

    fn select(mut self, columns: Vec<String>) -> QueryBuilder<HasSelect> {
        QueryBuilder {
            table: self.table,
            columns: Some(columns),
            conditions: self.conditions,
            _state: PhantomData,
        }
    }
}

impl QueryBuilder<HasSelect> {
    fn where_clause(mut self, condition: impl Into<String>) -> Self {
        self.conditions.push(condition.into());
        self
    }

    fn execute(&self) -> Result<Vec<Row>, DbError> {
        // Execute the query with columns known to exist
        todo!()
    }
}
