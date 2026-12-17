use dioxus::prelude::*;
use omniflow_api::flows::{create_flow, list_flows};

use crate::{message, Route};

#[component]
pub fn Dashboard() -> Element {
    let mut flows = use_resource(list_flows);
    let mut name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        match create_flow(name()).await {
            Ok(_) => {
                name.set(String::new());
                error.set(None);
                flows.restart();
            }
            Err(e) => error.set(Some(message(&e))),
        }
    };

    rsx! {
        h1 { "Alur kerja" }
        form { class: "row", onsubmit: submit,
            input { placeholder: "Nama alur baru", value: "{name}", oninput: move |e| name.set(e.value()) }
            button { r#type: "submit", "Tambah" }
        }
        if let Some(text) = error() {
            p { class: "error", "{text}" }
        }
        match &*flows.read_unchecked() {
            None => rsx! { p { "Memuat..." } },
            Some(Err(e)) => rsx! { p { class: "error", {message(e)} } },
            Some(Ok(list)) if list.is_empty() => rsx! { p { class: "muted", "Belum ada alur." } },
            Some(Ok(list)) => rsx! {
                ul {
                    for flow in list.clone() {
                        li { key: "{flow.id}",
                            Link { to: Route::FlowDetail { id: flow.id.clone() }, "{flow.name}" }
                            span { class: "muted", "{flow.steps.len()} langkah · {flow.status:?}" }
                        }
                    }
                }
            },
        }
    }
}
