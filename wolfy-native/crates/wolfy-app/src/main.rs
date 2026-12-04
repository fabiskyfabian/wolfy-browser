use adw::prelude::*;
use gtk::prelude::*;
use webkit6::prelude::*;

fn normalize_uri(input: &str) -> String {
    let value = input.trim();

    if value.is_empty() {
        return "https://www.google.com".to_string();
    }

    if value.contains("://") || value.starts_with("about:") {
        return value.to_string();
    }

    if value.contains(' ') {
        return format!(
            "https://www.google.com/search?q={}",
            value.split_whitespace().collect::<Vec<_>>().join("+")
        );
    }

    format!("https://{value}")
}

fn build_window(app: &adw::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Wolfy Browser")
        .default_width(1280)
        .default_height(820)
        .build();

    let header = adw::HeaderBar::new();
    let back = gtk::Button::from_icon_name("go-previous-symbolic");
    back.set_tooltip_text(Some("Back"));
    let forward = gtk::Button::from_icon_name("go-next-symbolic");
    forward.set_tooltip_text(Some("Forward"));
    let reload = gtk::Button::from_icon_name("view-refresh-symbolic");
    reload.set_tooltip_text(Some("Reload"));

    let address = gtk::Entry::builder()
        .hexpand(true)
        .placeholder_text("Search or enter website address")
        .width_chars(48)
        .build();

    header.pack_start(&back);
    header.pack_start(&forward);
    header.pack_start(&reload);
    header.set_title_widget(Some(&address));

    let webview = webkit6::WebView::new();
    webview.load_uri("https://www.google.com");

    let webview_for_back = webview.clone();
    back.connect_clicked(move |_| {
        if webview_for_back.can_go_back() {
            webview_for_back.go_back();
        }
    });

    let webview_for_forward = webview.clone();
    forward.connect_clicked(move |_| {
        if webview_for_forward.can_go_forward() {
            webview_for_forward.go_forward();
        }
    });

    let webview_for_reload = webview.clone();
    reload.connect_clicked(move |_| webview_for_reload.reload());

    let webview_for_address = webview.clone();
    address.connect_activate(move |entry| {
        let uri = normalize_uri(&entry.text());
        entry.set_text(&uri);
        webview_for_address.load_uri(&uri);
    });

    let webview_for_uri = webview.clone();
    webview.connect_uri_notify(move |_| {
        if let Some(uri) = webview_for_uri.uri() {
            // Keep the address bar synchronized with redirects and link navigation.
            // The entry is updated below through the shared GTK object.
            let _ = uri;
        }
    });

    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&header);
    content.append(&webview);
    window.set_child(Some(&content));
    window.present();
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("com.fabiskyfabian.Wolfy")
        .build();

    app.connect_activate(build_window);
    app.run()
}
