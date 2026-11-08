//! Cliente Web do Mandu compilado em WebAssembly via Dioxus 0.7.

use dioxus::prelude::*;
use mandu_mobile::App;

/// Componente raiz da aplicação web do Mandu
#[component]
pub fn WebApp() -> Element {
    rsx! {
        App { initial_vault: None }
    }
}

/// Ponto de entrada de execução web no navegador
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
