use axum::{
    Router, 
    http::header, 
    routing::get,
    http::StatusCode,
    response::IntoResponse,
    body::Body,
    http::Response,
    extract::Query
};
use std::net::SocketAddr;
use tokio_util::io::ReaderStream;
use tokio::fs::File;
use futures::TryStreamExt;
use std::collections::HashMap;

// generically ask for something that implements the into response trait
async fn serve_file(Query(params): Query<HashMap<String, String>>) -> impl IntoResponse {
    println!("Received file serving request");
    let path_str = match params.get("name") {
        Some(file_name) => file_name,
        None => {
            return (StatusCode::BAD_REQUEST, "Missing name").into_response();
        } 
    };
    
    match File::open(path_str).await {
        Ok(file) => {
            // turn an async stream read into the http content body
            let stream = ReaderStream::new(file)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e));
            let body = Body::from_stream(stream);
            
            Response::builder()
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(body)
                .unwrap()
        }
        Err(_) => (axum::http::StatusCode::NOT_FOUND, "File not found").into_response(),
        
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/file", get(serve_file));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
