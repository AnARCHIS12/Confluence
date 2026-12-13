// SPDX-License-Identifier: AGPL-3.0-or-later

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;

    let weak_app = app.as_weak();
    app.on_search_requested(move |query| {
        if let Some(app) = weak_app.upgrade() {
            let query = query.trim().to_string();
            if query.is_empty() {
                app.set_status("Saisissez un intérêt, un sujet ou un projet.".into());
            } else {
                app.set_status(
                    "La recherche de profils volontaires sera connectée dans la prochaine étape.".into(),
                );
                println!("Confluence profile search query: {query}");
            }
        }
    });

    app.run()
}
