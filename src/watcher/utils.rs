pub fn detect_desktop_environment() -> &'static str {
    let xdg = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let xdg = xdg.to_lowercase();
    if xdg.contains("kde") || xdg.contains("plasma") {
        "kde"
    } else if xdg.contains("gnome") || xdg.contains("unity") || xdg.contains("pop") {
        "gnome"
    } else {
        // fallback: check DESKTOP_SESSION too
        let session = std::env::var("DESKTOP_SESSION").unwrap_or_default();
        let session = session.to_lowercase();
        if session.contains("plasma") || session.contains("kde") {
            "kde"
        } else {
            "gnome"
        }
    }
}
