use dioxus::prelude::*;

/// Committee split view: the queue on the left, the detail on the right.
/// Each pane scrolls on its own; below 960 px they stack.
#[component]
pub fn SplitView(list_label: String, list: Element, detail: Element) -> Element {
    rsx! {
        div { class: "split",
            nav { class: "split-list", "aria-label": "{list_label}", {list} }
            section { class: "split-detail", {detail} }
        }
    }
}
