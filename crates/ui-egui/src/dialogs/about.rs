//! Help ▸ About: the framework's hosted About dialog for FIND PDF.

use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutTab, Credits, HostedAbout};

use crate::PdfCraftApp;

/// What the About tab shows: FIND PDF's name, blurb, version and icon mark.
fn info() -> AboutInfo {
    AboutInfo::new(
        "FIND PDF",
        tl!("Local, private PDF reader and editor."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("FIND PDF", crate::brand::MARK_SVG))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        let empty_credits = Credits::new(Vec::new(), Vec::new(), 0);
        crate::dialogs::host::open(self, HostedAbout::new(info(), empty_credits).tab(tab));
    }

    /// Opens the link the user activated in the About window, if any.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}
