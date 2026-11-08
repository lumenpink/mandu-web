use dioxus::prelude::*;
use mandu_mobile::App;

#[component]
pub fn WebApp() -> Element {
    rsx! {
        App { initial_vault: None }
    }
}

pub fn run_web() {
    dioxus::launch(WebApp);
}

/// Retorna o nome canônico do pacote web
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Retorna a versão canônica do pacote web
pub fn package_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
