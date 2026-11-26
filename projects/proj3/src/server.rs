use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use serde::Serialize;

use crate::{metastore::Metastore, schema::TableId};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TableJson {
    table_id: TableId,
    name: String,
}

pub fn router(metastore: Arc<Metastore>) -> Router {
    Router::new()
        .route("/tables", get(get_tables))
        .route(
            "/table/{table_id}",
            get(not_implemented).delete(not_implemented),
        )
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

async fn not_implemented() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
