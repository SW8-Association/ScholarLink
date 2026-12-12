//! ScholarLink UI: student (mobile-first) and committee (desktop) surfaces.

use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        main {
            h1 { "{domain::PRODUCT_NAME}" }
            p { "API: {shared::API_BASE_PATH}" }
        }
    }
}
