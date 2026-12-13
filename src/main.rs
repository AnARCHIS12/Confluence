// SPDX-License-Identifier: AGPL-3.0-or-later

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;

    let weak_app = app.as_weak();
    app.on_search_requested(move |query| {
        if let Some(app) = weak_app.upgrade() {
            let query = query.trim().to_string();
            if query.is_empty() {
                app.set_status("Saisissez un sujet à rechercher.".into());
            } else {
                app.set_status(
                    "Le moteur de recherche local sera connecté dans la prochaine étape.".into(),
                );
                println!("Confluence search query: {query}");
            }
        }
    });

    app.run()
}
