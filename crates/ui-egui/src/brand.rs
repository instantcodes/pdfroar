//! FIND PDF brand assets: vector mark, square app icon, and light/dark full logos.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

pub(crate) const MARK_SVG: &[u8] = include_bytes!("../../../docs/brand/find-pdf-mark.svg");
const ICON_PNG: &[u8] = include_bytes!("../../../assets/brand/find-pdf-icon-128.png");
const LOGO_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/brand/find-pdf-logo-light.png");
const LOGO_DARK_PNG: &[u8] = include_bytes!("../../../assets/brand/find-pdf-logo-dark.png");

fn cached_texture(ctx: &egui::Context, key: &'static str, png_bytes: &[u8]) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(key);
    if let Some(tex) = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let img = craft_image_codecs::decode(png_bytes).ok()?;
    let color_image = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8());
    let handle = ctx.load_texture(key, color_image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

/// The square FIND PDF mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("FIND PDF".to_string(), MARK_SVG).extent(size).show(ui);
}

/// Compact FIND PDF icon + wordmark badge in the title bar. Returns `true` when clicked.
pub(crate) fn title_badge(ui: &mut egui::Ui) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(tex) = cached_texture(ui.ctx(), "find_pdf_icon_tex", ICON_PNG) {
            let resp = ui.add(
                egui::Image::from_texture(&tex)
                    .fit_to_exact_size(egui::vec2(20.0, 20.0))
                    .sense(egui::Sense::click()),
            );
            clicked |= resp.clicked();
        }
        let mut job = egui::text::LayoutJob::default();
        let font_id = egui::FontId::proportional(13.5);
        let find_color = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(244, 244, 246)
        } else {
            egui::Color32::from_rgb(23, 23, 25)
        };
        let pdf_color = egui::Color32::from_rgb(217, 58, 40);
        job.append("FIND ", 0.0, egui::TextFormat { font_id: font_id.clone(), color: find_color, ..Default::default() });
        job.append("PDF", 0.0, egui::TextFormat { font_id, color: pdf_color, ..Default::default() });
        let label_resp = ui.add(egui::Label::new(job).selectable(false).sense(egui::Sense::click()));
        clicked |= label_resp.clicked();
    });
    clicked
}

/// Full FIND PDF logo (icon + FIND PDF wordmark) on the Home welcome header, adapting to light/dark mode.
pub(crate) fn welcome_logo(ui: &mut egui::Ui) {
    let (key, bytes) = if ui.visuals().dark_mode {
        ("find_pdf_logo_dark_tex", LOGO_DARK_PNG)
    } else {
        ("find_pdf_logo_light_tex", LOGO_LIGHT_PNG)
    };
    if let Some(tex) = cached_texture(ui.ctx(), key, bytes) {
        let size = tex.size_vec2();
        let target_h = 96.0;
        let target_w = if size.y > 0.0 { target_h * (size.x / size.y) } else { 106.0 };
        ui.add(egui::Image::from_texture(&tex).fit_to_exact_size(egui::vec2(target_w, target_h)));
    }
}
