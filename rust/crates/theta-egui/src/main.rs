use theta_egui::ThetaApp;

const APP_NAME: &str = "Theta";

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([520.0, 640.0])
            .with_min_inner_size([320.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(ThetaApp::new(cc)))),
    )
}

/// The id of the `<canvas>` in index.html.
#[cfg(target_arch = "wasm32")]
const CANVAS_ID: &str = "theta_canvas";

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    eframe::WebLogger::init(log::LevelFilter::Info).ok();

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(CANVAS_ID))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok());
        let Some(canvas) = canvas else {
            log::error!("{APP_NAME}: no <canvas id=\"{CANVAS_ID}\"> on the page");
            return;
        };
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(ThetaApp::new(cc)))),
            )
            .await;
        if let Err(err) = started {
            log::error!("{APP_NAME} failed to start: {err:?}");
        }
    });
}
