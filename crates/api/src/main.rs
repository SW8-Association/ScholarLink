//! ScholarLink API server.

fn main() {
    println!(
        "api: {} on :3000 · {} · {}",
        shared::API_BASE_PATH,
        camdx::XROAD_CLIENT_ID,
        identity::PROVIDER_NAME,
    );
}
