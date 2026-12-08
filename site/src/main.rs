//! The X_eTaL idiom finder: the catalog searched, every verified idiom
//! run by the pinned X_eTaL in the browser, each editable and re-run.

mod app;

fn main() {
    console_error_panic_hook::set_once();
    finder_site::install();
    yew::Renderer::<app::App>::new().render();
}
