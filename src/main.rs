use std::path::{Path};
use warp::Filter;

#[tokio::main]
async fn main() {
    let build_dir: &Path = Path::new("build");
    
    let static_files = warp::fs::dir(build_dir).or(warp::fs::file("build/index.html"));

    warp::serve(static_files)
        .run(([127, 0, 0, 1], 80))
        .await;
}