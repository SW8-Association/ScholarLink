//! Pure `ScholarLink` domain: types, the application state machine, eligibility
//! rules and i18n keys. No IO and no async; compiles to `wasm32` and native.

/// Product name, shared by every surface.
pub const PRODUCT_NAME: &str = "ScholarLink";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_name_is_set() {
        assert_eq!(PRODUCT_NAME, "ScholarLink");
    }
}
