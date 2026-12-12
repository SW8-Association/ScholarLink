//! `DataExchange` port and the X-Road REST client for CamDX.

/// X-Road client identifier ScholarLink presents to CamDX.
pub const XROAD_CLIENT_ID: &str = "CAMDX-DEV/COM/SCHOLARLINK/APP";

/// Who is calling CamDX, for logs and the `X-Road-Client` header.
pub fn client_banner() -> String {
    format!("{} via {XROAD_CLIENT_ID}", domain::PRODUCT_NAME)
}
