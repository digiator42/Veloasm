use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Clone)]
struct Theme {
    dark: RwSignal<bool>,
}

#[allow(non_snake_case)]
#[component]
fn Badge() {
    let theme = use_context::<Theme>().expect("Theme context");
    view! { <span>{ move || if theme.dark.get() { "dark" } else { "light" } }</span> }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    provide_context(Theme { dark: signal!(false) });
    let theme = use_context::<Theme>().unwrap();

    mount(view! {
        <div>
            <h1>"Context"</h1>
            <button on:click={ move |_| theme.dark.set(!theme.dark.get()) }>"Toggle theme"</button>
            <p>"theme = " <Badge /></p>
        </div>
    });
}
