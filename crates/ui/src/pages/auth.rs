use dioxus::prelude::*;
use omniflow_contracts::{LoginRequest, RegisterRequest};

use crate::{message, Session};

#[component]
pub fn Auth() -> Element {
    let mut session = use_context::<Signal<Session>>();
    let mut registering = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        if busy() {
            return;
        }
        busy.set(true);
        error.set(None);

        let result = if registering() {
            omniflow_api::auth::register(RegisterRequest {
                name: name(),
                email: email(),
                password: password(),
            })
            .await
            .map(|_| ())
        } else {
            omniflow_api::auth::login(LoginRequest {
                email: email(),
                password: password(),
            })
            .await
            .map(|_| ())
        };

        // Read the profile back, which also proves the cookie was stored.
        let result = match result {
            Ok(()) => omniflow_api::auth::me().await,
            Err(e) => Err(e),
        };
        busy.set(false);
        match result {
            Ok(user) => session.set(Session::SignedIn(user)),
            Err(e) => error.set(Some(message(&e))),
        }
    };

    rsx! {
        main { class: "narrow",
            h1 { "Omniflow" }
            form { onsubmit: submit,
                if registering() {
                    label { "Nama"
                        input { value: "{name}", oninput: move |e| name.set(e.value()) }
                    }
                }
                label { "Email"
                    input { r#type: "email", value: "{email}", oninput: move |e| email.set(e.value()) }
                }
                label { "Kata sandi"
                    input { r#type: "password", value: "{password}", oninput: move |e| password.set(e.value()) }
                }
                if let Some(text) = error() {
                    p { class: "error", "{text}" }
                }
                button { r#type: "submit", disabled: busy(),
                    if registering() { "Daftar" } else { "Masuk" }
                }
            }
            button {
                class: "ghost",
                onclick: move |_| {
                    registering.toggle();
                    error.set(None);
                },
                if registering() { "Sudah punya akun? Masuk" } else { "Belum punya akun? Daftar" }
            }
        }
    }
}
