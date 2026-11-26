use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
};
use serde::Serialize;

use crate::{
    metastore::Metastore,
    schema::{LogicalType, TableId},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TableJson {
    table_id: TableId,
    name: String,
}

#[derive(Serialize)]
struct ColumnJson {
    name: String,
    #[serde(rename = "type")]
    typ: LogicalType,
}

#[derive(Serialize)]
struct TableSchemaJson {
    name: String,
    columns: Vec<ColumnJson>,
}

#[derive(Serialize)]
struct ErrorJson {
    message: String,
}

type ErrorResponse = (StatusCode, Json<ErrorJson>);

pub fn router(metastore: Arc<Metastore>) -> Router {
    Router::new()
        .route("/tables", get(get_tables))
        .route("/table/{table_id}", get(get_table).delete(not_implemented))
        .route("/table", put(not_implemented))
        .route("/query/{query_id}", get(not_implemented))
        .route("/query", post(not_implemented))
        .route("/result/{query_id}", get(not_implemented))
        .route("/error/{query_id}", get(not_implemented))
        .route("/system/info", get(not_implemented))
        .with_state(metastore)
}

async fn get_tables(State(metastore): State<Arc<Metastore>>) -> Json<Vec<TableJson>> {
    let schema = metastore.snapshot();
    let mut tables = Vec::new();
    for table in schema.tables.values() {
        tables.push(TableJson {
            table_id: table.tid,
            name: table.name.clone(),
        });
    }
    Json(tables)
}

async fn get_table(
    State(metastore): State<Arc<Metastore>>,
    Path(table_id): Path<String>,
) -> Result<Json<TableSchemaJson>, ErrorResponse> {
    let Ok(tid) = TableId::parse_str(&table_id) else {
        return Err(error(StatusCode::NOT_FOUND, format!("table {table_id} not found")));
    };
    let schema = metastore.snapshot();
    let Some(table) = schema.tables.get(&tid) else {
        return Err(error(StatusCode::NOT_FOUND, format!("table {table_id} not found")));
    };

    let mut columns = Vec::new();
    for column in &table.columns {
        columns.push(ColumnJson {
            name: column.name.clone(),
            typ: column.typ,
        });
    }
    Ok(Json(TableSchemaJson {
        name: table.name.clone(),
        columns,
    }))
}

fn error(status: StatusCode, message: String) -> ErrorResponse {
    (status, Json(ErrorJson { message }))
}

async fn not_implemented() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
