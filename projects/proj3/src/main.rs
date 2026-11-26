use std::{env, path::PathBuf, sync::Arc};

use anyhow::{Context, Result};
use proj3::{metastore::Metastore, server::router};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let data_dir = args.get(1).map_or("metastore", |s| s.as_str());
    let port = args.get(2).map_or("8080", |s| s.as_str());

    let metastore = Arc::new(Metastore::open(PathBuf::from(data_dir))?);
    let address = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    println!("listening on {address}, data in {data_dir}");
    axum::serve(listener, router(metastore))
        .await
        .context("server failed")?;
    Ok(())
}
