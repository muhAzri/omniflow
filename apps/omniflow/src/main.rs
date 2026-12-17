#[cfg(feature = "server")]
mod bootstrap;

#[cfg(not(feature = "server"))]
fn main() {
    // Native clients must know where the server is. It is baked in at build
    // time; without it Dioxus falls back to the dev server on 127.0.0.1:8080.
    #[cfg(any(feature = "desktop", feature = "mobile"))]
    if let Some(url) = option_env!("OMNIFLOW_SERVER_URL") {
        dioxus::fullstack::set_server_url(url);
    }

    dioxus::launch(omniflow_ui::App);
}

#[cfg(feature = "server")]
fn main() {
    dioxus::serve(bootstrap::router);
}
