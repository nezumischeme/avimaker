use sycamore::prelude::*;
use sycamore::web::wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[component]
fn App() -> View {
    let canvas_ref = create_node_ref();
    on_mount(move || {
        let canvas = canvas_ref.get();
        if let Some(canvas) = canvas.dyn_into::<HtmlCanvasElement>().ok() {
            let context = canvas
                .get_context("2d")
                .expect("Failed to get 2D context")
                .unwrap()
                .dyn_into::<web_sys::CanvasRenderingContext2d>()
                .expect("Failed to cast to CanvasRenderingContext2d");
        
            context.begin_path();
            // Draw the outer circle
            context.arc(75.0, 75.0, 50.0, 0.0, std::f64::consts::PI * 2.0).unwrap();

            // Draw the mouth
            context.move_to(110.0, 75.0);
            context.arc(75.0, 75.0, 35.0, 0.0, std::f64::consts::PI).unwrap();

            // Draw the left eye
            context.move_to(65.0, 65.0);
            context.arc(60.0, 65.0, 5.0, 0.0, std::f64::consts::PI * 2.0).unwrap();

            // Draw the right eye
            context.move_to(95.0, 65.0);
            context.arc(90.0, 65.0, 5.0, 0.0, std::f64::consts::PI * 2.0).unwrap();

            context.stroke();
        } else {
            web_sys::console::error_1(&JsValue::from_str("Failed to get canvas element"));
            return;
        }
    });

    view! {
        div {
            h1 { "Hello" }
            canvas (
                width="800",
                height="600",
                r#ref=canvas_ref
            ) {}
        }
    }
}

fn main() {
    sycamore::render(App);
}
