use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, put},
};
use proj2::{Batch, ColumnBuffer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    copy::copy_csv,
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType, TableId},
    select::select,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExecuteQueryJson {
    query_definition: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CopyQueryJson {
    source_filepath: String,
    destination_table_name: String,
    destination_columns: Option<Vec<String>>,
    #[serde(default)]
    does_csv_contain_header: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectQueryJson {
    table_name: Option<String>,
    #[serde(default)]
    column_clauses: Vec<ColumnReferenceJson>,
    limit_clause: Option<LimitJson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ColumnReferenceJson {
    table_name: String,
    column_name: String,
}

#[derive(Deserialize)]
struct LimitJson {
    limit: usize,
}

enum RequestType {
    Copy {
        source: PathBuf,
        table: String,
        has_header: bool,
        columns: Option<Vec<String>>,
    },
    Select {
        table: String,
        columns: Option<Vec<String>>,
        limit: Option<usize>,
    },
}

impl RequestType {
    fn table(&self) -> &str {
        match self {
            RequestType::Copy { table, .. } => table,
            RequestType::Select { table, .. } => table,
        }
    }
}

type QueryId = Uuid;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "UPPERCASE")]
enum QueryStatus {
    Created,
    Running,
    Completed,
    Failed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShallowQueryJson {
    query_id: QueryId,
    status: QueryStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QueryJson {
    query_id: QueryId,
    status: QueryStatus,
    is_result_available: bool,
    query_definition: Value,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ResultRequestJson {
    row_limit: Option<usize>,
    #[serde(default)]
    flush_result: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultChunkJson {
    row_count: usize,
    columns: Vec<Value>,
}

struct Query {
    definition: Value,
    status: QueryStatus,
    result: Option<Vec<Batch>>,
    error: Option<String>,
}

pub struct ServerState {
    metastore: Metastore,
    data_dir: PathBuf,
    queries: Mutex<HashMap<QueryId, Query>>,
}

impl ServerState {
    pub fn new(metastore: Metastore, data_dir: PathBuf) -> Arc<ServerState> {
        Arc::new(ServerState {
            metastore,
            data_dir,
            queries: Mutex::new(HashMap::new()),
        })
    }

    fn queries(&self) -> MutexGuard<'_, HashMap<QueryId, Query>> {
        self.queries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn register(&self, definition: Value) -> QueryId {
        let id = QueryId::new_v4();
        let query = Query {
            definition,
            status: QueryStatus::Created,
            result: None,
            error: None,
        };
        self.queries().insert(id, query);
        id
    }

    fn run(&self, id: QueryId, req_type: RequestType) {
        {
            let mut queries = self.queries();
            if let Some(query) = queries.get_mut(&id) {
                query.status = QueryStatus::Running;
            }
        }

        let outcome = match req_type {
            RequestType::Copy {
                source,
                table,
                has_header,
                columns,
            } => copy_csv(
                &self.metastore,
                &self.data_dir,
                &source,
                &table,
                has_header,
                columns,
            )
            .map(|()| None),
            RequestType::Select {
                table,
                columns,
                limit,
            } => select(
                &self.metastore,
                &self.data_dir,
                &table,
                columns.as_deref(),
                limit,
            )
            .map(Some),
        };

        let mut queries = self.queries();
        let Some(query) = queries.get_mut(&id) else {
            return;
        };
        match outcome {
            Ok(result) => {
                query.status = QueryStatus::Completed;
                query.result = result;
            }
            Err(e) => {
                query.status = QueryStatus::Failed;
                query.error = Some(format!("{e:#}"));
            }
        }
    }
}

pub fn router(state: Arc<ServerState>) -> Router {
    Router::new()
        .route("/tables", get(get_tables))
        .route("/table/{table_id}", get(get_table).delete(delete_table))
        .route("/table", put(create_table))
        .route("/queries", get(get_queries))
        .route("/query/{query_id}", get(get_query))
        .route("/query", post(submit_query))
        .route("/result/{query_id}", get(get_result))
        .route("/error/{query_id}", get(get_error))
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

async fn submit_query(
    State(state): State<Arc<ServerState>>,
    body: Bytes,
) -> Result<Json<QueryId>, ProblemsResponse> {
    let request: ExecuteQueryJson = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(e) => {
            return Err(problems(
                StatusCode::BAD_REQUEST,
                format!("invalid request body: {e}"),
            ));
        }
    };

    let req_type = match parse_request_type(&request.query_definition) {
        Ok(req_type) => req_type,
        Err(message) => return Err(problems(StatusCode::BAD_REQUEST, message)),
    };

    let table = req_type.table();
    if state.metastore.snapshot().find_table(table).is_none() {
        return Err(problems(
            StatusCode::BAD_REQUEST,
            format!("table {table} not found"),
        ));
    }

    let id = state.register(request.query_definition);
    let state_clone = Arc::clone(&state);
    tokio::task::spawn_blocking(move || state_clone.run(id, req_type));

    Ok(Json(id))
}

async fn get_queries(State(state): State<Arc<ServerState>>) -> Json<Vec<ShallowQueryJson>> {
    let queries = state.queries();
    let mut list = Vec::new();
    for (id, query) in queries.iter() {
        list.push(ShallowQueryJson {
            query_id: *id,
            status: query.status,
        });
    }
    Json(list)
}

async fn get_query(
    State(state): State<Arc<ServerState>>,
    Path(query_id): Path<String>,
) -> Result<Json<QueryJson>, ErrorResponse> {
    let Ok(id) = QueryId::parse_str(&query_id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };
    let queries = state.queries();
    let Some(query) = queries.get(&id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };

    Ok(Json(QueryJson {
        query_id: id,
        status: query.status,
        is_result_available: query.result.is_some(),
        query_definition: query.definition.clone(),
    }))
}

async fn get_result(
    State(state): State<Arc<ServerState>>,
    Path(query_id): Path<String>,
    body: Bytes,
) -> Result<Json<Vec<ResultChunkJson>>, ErrorResponse> {
    let mut request = ResultRequestJson::default();
    if !body.is_empty() {
        request = match serde_json::from_slice(&body) {
            Ok(request) => request,
            Err(e) => {
                return Err(error(
                    StatusCode::BAD_REQUEST,
                    format!("invalid request body: {e}"),
                ));
            }
        };
    }

    let Ok(id) = QueryId::parse_str(&query_id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };
    let mut queries = state.queries();
    let Some(query) = queries.get_mut(&id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };
    let Some(batches) = &query.result else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            format!("result of query {query_id} is not available"),
        ));
    };

    let chunks = result_json(batches, request.row_limit);
    if request.flush_result {
        query.result = None;
    }
    Ok(Json(chunks))
}

async fn get_error(
    State(state): State<Arc<ServerState>>,
    Path(query_id): Path<String>,
) -> Result<ProblemsResponse, ErrorResponse> {
    let Ok(id) = QueryId::parse_str(&query_id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };
    let queries = state.queries();
    let Some(query) = queries.get(&id) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("query {query_id} not found"),
        ));
    };
    let Some(message) = &query.error else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            format!("error of query {query_id} is missing"),
        ));
    };
    Ok(problems(StatusCode::OK, message.clone()))
}

fn result_json(batches: &[Batch], row_limit: Option<usize>) -> Vec<ResultChunkJson> {
    let Some(first) = batches.first() else {
        return Vec::new();
    };

    let mut columns: Vec<Vec<Value>> = Vec::new();
    for _ in &first.columns {
        columns.push(Vec::new());
    }

    let mut remaining = row_limit.unwrap_or(usize::MAX);
    let mut row_count = 0;
    for batch in batches {
        if remaining == 0 {
            break;
        }
        let rows = batch.rows.min(remaining);

        for (c, column) in batch.columns.iter().enumerate() {
            for i in 0..rows {
                let value = match column {
                    ColumnBuffer::Int64(values) => json!(values[i]),
                    ColumnBuffer::Boolean(values) => json!(values[i]),
                    ColumnBuffer::Varchar(_) => json!(batch.row(i).varchar(c)),
                };
                columns[c].push(value);
            }
        }

        row_count += rows;
        remaining -= rows;
    }

    let mut json_columns = Vec::new();
    for column in columns {
        json_columns.push(Value::Array(column));
    }
    vec![ResultChunkJson {
        row_count,
        columns: json_columns,
    }]
}

fn parse_request_type(definition: &Value) -> Result<RequestType, String> {
    if definition.get("sourceFilepath").is_some() {
        parse_copy(definition)
    } else {
        parse_select(definition)
    }
}

fn parse_copy(definition: &Value) -> Result<RequestType, String> {
    let copy: CopyQueryJson = match serde_json::from_value(definition.clone()) {
        Ok(copy) => copy,
        Err(e) => return Err(format!("invalid COPY query: {e}")),
    };
    Ok(RequestType::Copy {
        source: PathBuf::from(copy.source_filepath),
        table: copy.destination_table_name,
        has_header: copy.does_csv_contain_header,
        columns: copy.destination_columns,
    })
}

fn parse_select(definition: &Value) -> Result<RequestType, String> {
    let query: SelectQueryJson = match serde_json::from_value(definition.clone()) {
        Ok(query) => query,
        Err(e) => return Err(format!("invalid SELECT query: {e}")),
    };

    let mut limit = None;
    if let Some(clause) = query.limit_clause {
        limit = Some(clause.limit);
    }

    if let Some(table) = query.table_name {
        return Ok(RequestType::Select {
            table,
            columns: None,
            limit,
        });
    }

    let Some(first) = query.column_clauses.first() else {
        return Err("SELECT needs at least one column".to_string());
    };
    let table = first.table_name.clone();

    let mut columns = Vec::new();
    for clause in query.column_clauses {
        if clause.table_name != table {
            return Err("all columns must come from one table".to_string());
        }
        columns.push(clause.column_name);
    }

    Ok(RequestType::Select {
        table,
        columns: Some(columns),
        limit,
    })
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
