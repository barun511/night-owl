use std::path::Path;

use dotenvy::from_filename_iter;

fn main() {
    // We assume that if this doesn't exist the environment variables were injected by the
    // container.
    if !Path::new("../.env").exists() {
        return;
    }

    println!("cargo::rerun-if-changed=../.env");

    for item in from_filename_iter(".env").unwrap() {
        let (key, val) = item.unwrap();
        if key != "DOCKER_DATABASE_URL" {
            println!("cargo::rustc-env={}={}", key, val);
        }
    }
}
