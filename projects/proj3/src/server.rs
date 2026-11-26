use std::sync::Arc;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType, TableId},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TableJson {
    table_id: TableId,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct ColumnJson {
    name: String,
    #[serde(rename = "type")]
    typ: LogicalType,
}

#[derive(Serialize, Deserialize)]
struct TableSchemaJson {
    name: String,
    columns: Vec<ColumnJson>,
}

#[derive(Serialize)]
struct ErrorJson {
    message: String,
}

type ErrorResponse = (StatusCode, Json<ErrorJson>);

type ProblemsResponse = (StatusCode, Json<Value>);

#[derive(Serialize)]
struct SystemInfoJson {
    version: String,
    author: String,
}

pub struct ServerState {
    metastore: Metastore,
}

impl ServerState {
    pub fn new(metastore: Metastore) -> Arc<ServerState> {
        Arc::new(ServerState { metastore })
    }
}

pub fn router(state: Arc<ServerState>) -> Router {
    Router::new()
        .route("/tables", get(get_tables))
        .route("/table/{table_id}", get(get_table).delete(delete_table))
        .route("/table", put(create_table))
        .route("/query/{query_id}", get(not_implemented))
        .route("/query", post(not_implemented))
        .route("/result/{query_id}", get(not_implemented))
        .route("/error/{query_id}", get(not_implemented))
        .route("/system/info", get(system_info))
        .with_state(state)
}

async fn get_tables(State(state): State<Arc<ServerState>>) -> Json<Vec<TableJson>> {
    let schema = state.metastore.snapshot();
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
    State(state): State<Arc<ServerState>>,
    Path(table_id): Path<String>,
) -> Result<Json<TableSchemaJson>, ErrorResponse> {
    let Ok(tid) = TableId::parse_str(&table_id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("table {table_id} not found"),
        ));
    };
    let schema = state.metastore.snapshot();
    let Some(table) = schema.tables.get(&tid) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("table {table_id} not found"),
        ));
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

async fn delete_table(
    State(state): State<Arc<ServerState>>,
    Path(table_id): Path<String>,
) -> Result<StatusCode, ErrorResponse> {
    let Ok(tid) = TableId::parse_str(&table_id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("table {table_id} not found"),
        ));
    };
    if !state.metastore.snapshot().tables.contains_key(&tid) {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("table {table_id} not found"),
        ));
    }
    if let Err(e) = state.metastore.drop_table(tid) {
        return Err(error(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")));
    }
    Ok(StatusCode::OK)
}

async fn create_table(
    State(state): State<Arc<ServerState>>,
    body: Bytes,
) -> Result<Json<TableId>, ProblemsResponse> {
    let request: TableSchemaJson = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(e) => {
            return Err(problems(
                StatusCode::BAD_REQUEST,
                format!("invalid request body: {e}"),
            ));
        }
    };

    let mut columns = Vec::new();
    for column in request.columns {
        columns.push(ColumnMeta {
            name: column.name,
            typ: column.typ,
        });
    }

    match state.metastore.create_table(request.name, columns) {
        Ok(tid) => Ok(Json(tid)),
        Err(e) => Err(problems(StatusCode::BAD_REQUEST, format!("{e:#}"))),
    }
}

async fn system_info() -> Json<SystemInfoJson> {
    Json(SystemInfoJson {
        version: env!("CARGO_PKG_VERSION").to_string(),
        author: "Jakub Graczyk".to_string(),
    })
}

fn error(status: StatusCode, message: String) -> ErrorResponse {
    (status, Json(ErrorJson { message }))
}

// Return the first error asap, always one element
fn problems(status: StatusCode, message: String) -> ProblemsResponse {
    (status, Json(json!({ "problems": [{ "error": message }] })))
}

async fn not_implemented() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
