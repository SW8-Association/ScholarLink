//! ScholarLink API server.

fn main() {
    println!(
        "api: {} on :3000 · {} · {}",
        shared::API_BASE_PATH,
        camdx::client_banner(),
        identity::sign_in_label(),
    );
}
