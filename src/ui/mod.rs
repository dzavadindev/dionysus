mod animation;
mod style;
pub mod window;

use dionysus::core::config::Config;
use relm4::gtk;

/// Keeps a single provider registered so each reload replaces, rather than
/// stacks, application styles on the display.
#[derive(Debug)]
pub struct StyleSheet {
    provider: gtk::CssProvider,
}

impl StyleSheet {
    pub fn new(config: &Config) -> Self {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(&style::css(config));
        let display = gtk::gdk::Display::default().expect("GTK display must exist during UI init");
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        Self { provider }
    }

    pub fn update(&self, config: &Config) {
        self.provider.load_from_string(&style::css(config));
    }
}
