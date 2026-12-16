use wasm_bindgen::prelude::*;
use veloasm::velo_ast::View;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        match veloasm::fetch_json::<View>("/view.json").await {
            Ok(view) => {
                veloasm::mount(veloasm::ast::mount(&view));
            }
            Err(error) => {
                let message = format!("Could not load /view.json: {error}");
                if let Some(body) = veloasm::document().body() {
                    body.set_text_content(Some(&message));
                }
            }
        }
    });
}
