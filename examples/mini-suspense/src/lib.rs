use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let data = create_resource(|| async {
        gloo_timers::future::TimeoutFuture::new(800).await;
        "loaded"
    });

    mount(view! {
        <div>
            <h1>"Suspense"</h1>
            <Suspense
                loading={ data.loading() }
                fallback={ view! { <p>"loading…"</p> } }
            >
                <p>{ data.value().unwrap_or("none") }</p>
            </Suspense>
        </div>
    });
}
