//! Cross-platform UI. The same components run on web, desktop and mobile.

use dioxus::prelude::*;
use omniflow_contracts::UserDto;

mod pages;

use pages::{Dashboard, FlowDetail};

#[derive(Routable, Clone, Debug, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Dashboard {},
    #[route("/flows/:id")]
    FlowDetail { id: String },
}

#[derive(Clone, Debug, PartialEq)]
enum Session {
    Loading,
    Anonymous,
    SignedIn(UserDto),
}

/// Turns a server function error into a sentence for the user.
fn message(error: &ServerFnError) -> String {
    match error {
        ServerFnError::ServerError { message, .. } => message.clone(),
        _ => "Tidak bisa terhubung ke server".to_owned(),
    }
}

#[component]
pub fn App() -> Element {
    let mut session = use_context_provider(|| Signal::new(Session::Loading));

    // Restore an existing session (the cookie) on start-up.
    use_future(move || async move {
        let next = match omniflow_api::auth::me().await {
            Ok(user) => Session::SignedIn(user),
            Err(_) => Session::Anonymous,
        };
        session.set(next);
    });

    rsx! {
        Head {}
        match session() {
            Session::Loading => rsx! { p { class: "center", "Memuat..." } },
            Session::Anonymous => rsx! { pages::Auth {} },
            Session::SignedIn(_) => rsx! { Router::<Route> {} },
        }
    }
}

/// Separate component without props, so it renders only once.
#[component]
fn Head() -> Element {
    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        document::Style { {include_str!("../assets/main.css")} }
    }
}

#[component]
fn Shell() -> Element {
    let mut session = use_context::<Signal<Session>>();
    let name = match session() {
        Session::SignedIn(user) => user.name,
        _ => String::new(),
    };

    rsx! {
        header {
            Link { to: Route::Dashboard {}, class: "brand", "Omniflow" }
            span { class: "spacer" }
            span { class: "muted", "{name}" }
            button {
                class: "ghost",
                onclick: move |_| async move {
                    if omniflow_api::auth::logout().await.is_ok() {
                        session.set(Session::Anonymous);
                    }
                },
                "Keluar"
            }
        }
        main { Outlet::<Route> {} }
    }
}
