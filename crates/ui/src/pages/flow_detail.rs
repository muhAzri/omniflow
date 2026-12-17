use dioxus::prelude::*;
use omniflow_api::flows::{add_step, complete_next_step, get_flow};

use crate::message;

#[component]
pub fn FlowDetail(id: ReadSignal<String>) -> Element {
    // Re-runs when the route id changes.
    let mut flow = use_resource(move || get_flow(id()));
    let mut title = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        match add_step(id(), title()).await {
            Ok(_) => {
                title.set(String::new());
                error.set(None);
                flow.restart();
            }
            Err(e) => error.set(Some(message(&e))),
        }
    };

    let advance = move |_| async move {
        match complete_next_step(id()).await {
            Ok(_) => {
                error.set(None);
                flow.restart();
            }
            Err(e) => error.set(Some(message(&e))),
        }
    };

    rsx! {
        match &*flow.read_unchecked() {
            None => rsx! { p { "Memuat..." } },
            Some(Err(e)) => rsx! { p { class: "error", {message(e)} } },
            Some(Ok(current)) => rsx! {
                h1 { "{current.name}" }
                p { class: "muted", "Status: {current.status:?}" }
                ol {
                    for (index, step) in current.steps.clone().into_iter().enumerate() {
                        li { key: "{index}", class: if step.done { "done" } else { "" }, "{step.title}" }
                    }
                }
                form { class: "row", onsubmit: submit,
                    input { placeholder: "Langkah baru", value: "{title}", oninput: move |e| title.set(e.value()) }
                    button { r#type: "submit", "Tambah" }
                }
                button { disabled: current.steps.iter().all(|s| s.done), onclick: advance, "Selesaikan langkah berikutnya" }
            },
        }
        if let Some(text) = error() {
            p { class: "error", "{text}" }
        }
    }
}
