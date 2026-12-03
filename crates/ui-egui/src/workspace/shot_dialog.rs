//! Screenshot (Modeling): a dialog over the workspace, as observed. Its header holds the title, the grid, see-through
//! background and edge switches and the size; Generative Render, copy, save and Done on the right. Under it, the
//! picture as it will be taken, and its size in pixels.

use egui::{Align2, Color32, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::Workspace;
use super::toolbar::UiAction;
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens, radius};

/// The sizes, as the size popup lists them (the setting keeps its index).
const SIZES: &[&str] = &["1x", "2x", "Full HD", "4K", "8K"];

/// The preview: the picture taken for the switches as they were, kept until one of them changes.
pub(crate) struct ShotPreview {
    texture: egui::TextureHandle,
    size: [u32; 2],
    key: (bool, bool, bool, u32, u32),
}

impl Workspace {
    fn shot_key(&self) -> (bool, bool, bool, u32, u32) {
        let s = &self.settings;
        let mode = match self.display {
            shapecraft_render::DisplayMode::Wireframe => 1 << 16,
            shapecraft_render::DisplayMode::XRay => 2 << 16,
            _ => 0,
        };
        (s.shot_grid, s.shot_transparent, s.shot_edges, self.view_rect.width() as u32 | mode, self.view_rect.height() as u32)
    }
}

pub(super) fn dialog(ws: &mut Workspace, ui: &mut Ui, full: Rect) {
    let p = ui.painter().clone();
    // Pop-up menus over the picture.
    let top = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("shot-menus")));
    p.rect_filled(full, 0.0, Color32::from_black_alpha(110));
    // The panel: most of the window, as observed (about 76 % wide, a little shorter than the window).
    // 76% by 83% of the window (1400×1100 in a 1840×1324 one), centred on it.
    let panel = Rect::from_center_size(full.center(), vec2(full.width() * 0.761, full.height() * 0.831));
    let _ = ui.interact(panel, ui.scope_id().with("shot-panel"), Sense::click());
    p.rect_filled(panel, radius(12), theme::c(0x1e1e20));
    p.rect_stroke(panel, radius(12), Stroke::new(1.0, theme::c(0x3a3a3c)), StrokeKind::Inside);
    let head = Rect::from_min_size(panel.min, vec2(panel.width(), 52.0));
    p.hline(panel.x_range(), head.bottom(), Stroke::new(1.0, theme::c(0x2e2e30)));
    p.text(
        pos2(head.left() + 17.0, head.center().y),
        Align2::LEFT_CENTER,
        crate::i18n::tr("Screenshot"),
        theme::strong(14.0),
        Tokens::text_strong(),
    );

    // The switches, in the middle: how the bodies are drawn, then grid, see-through background, body edges (lit when
    // on), then the size.
    let mid = head.center();
    {
        use shapecraft_render::DisplayMode as D;
        const MODES: &[&str] = &["Shaded", "Wireframe", "X-Ray"];
        let k = match ws.display {
            D::Wireframe => 1,
            D::XRay => 2,
            _ => 0,
        };
        let mr = Rect::from_center_size(pos2(mid.x - 118.0, mid.y), vec2(38.0, 24.0));
        p.rect_stroke(mr, radius(6), Stroke::new(1.0, theme::c(0x48484b)), StrokeKind::Inside);
        icons::paint(&p, Rect::from_center_size(pos2(mr.left() + 13.0, mid.y), vec2(15.0, 15.0)), Icon::DisplayModes, Tokens::text());
        icons::paint(&p, Rect::from_center_size(pos2(mr.right() - 9.0, mid.y), vec2(9.0, 9.0)), Icon::ChevronDown, Tokens::text());
        let menu_id = ui.scope_id().with("shot-mode-menu");
        let resp = ui.interact(mr, ui.scope_id().with("shot-mode"), Sense::click()).on_hover_text(crate::i18n::tr(MODES[k]));
        if resp.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(menu_id, !d.get_temp::<bool>(menu_id).unwrap_or(false)));
        }
        if ui.ctx().data(|d| d.get_temp::<bool>(menu_id)).unwrap_or(false) {
            let menu = Rect::from_min_size(mr.left_bottom() + vec2(0.0, 4.0), vec2(130.0, MODES.len() as f32 * 24.0 + 8.0));
            top.rect_filled(menu, radius(8), theme::c(0x2c2c2e));
            for (i, name) in MODES.iter().enumerate() {
                let row = Rect::from_min_size(menu.min + vec2(4.0, 4.0 + i as f32 * 24.0), vec2(menu.width() - 8.0, 24.0));
                let r = ui.interact(row, ui.scope_id().with(("shot-mode-row", i)), Sense::click());
                if r.hovered() {
                    top.rect_filled(row, radius(5), Tokens::accent());
                }
                top.text(
                    row.left_center() + vec2(22.0, 0.0),
                    Align2::LEFT_CENTER,
                    crate::i18n::tr(name),
                    theme::body(12.0),
                    Tokens::text_strong(),
                );
                if i == k {
                    top.text(row.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, "✓", theme::body(12.0), Tokens::text_strong());
                }
                if r.clicked() {
                    ws.display = [D::Shaded, D::Wireframe, D::XRay][i];
                    ui.ctx().data_mut(|d| d.insert_temp(menu_id, false));
                }
            }
        }
    }
    let switches = [
        (Icon::ShotGrid, ws.settings.shot_grid, UiAction::ShotGrid, "Grid"),
        (Icon::ShotChecker, ws.settings.shot_transparent, UiAction::ShotTransparency, "Transparency"),
        (Icon::Body, ws.settings.shot_edges, UiAction::ShotEdges, "Body Edges"),
    ];
    let mut x = mid.x - 70.0;
    for (k, (icon, on, action, tip)) in switches.into_iter().enumerate() {
        let r = Rect::from_center_size(pos2(x, mid.y), vec2(26.0, 26.0));
        let resp = ui.interact(r, ui.scope_id().with(("shot-switch", k)), Sense::click()).on_hover_text(crate::i18n::tr(tip));
        let bg = if on {
            Tokens::accent().gamma_multiply(0.35)
        } else if resp.hovered() {
            theme::c(0x2c2c2e)
        } else {
            Color32::TRANSPARENT
        };
        p.rect_filled(r, radius(6), bg);
        icons::paint(&p, r.shrink(5.0), icon, if on { theme::c(0x7aa2ff) } else { Tokens::text() });
        if resp.clicked() {
            ws.ui_action(action);
        }
        x += 30.0;
    }
    // The size popup: "1x ⌄".
    let res = ws.variant("Resolution");
    let size_r = Rect::from_center_size(pos2(x + 18.0, mid.y), vec2(46.0, 24.0));
    p.rect_stroke(size_r, radius(6), Stroke::new(1.0, theme::c(0x48484b)), StrokeKind::Inside);
    p.text(
        size_r.center() - vec2(5.0, 0.0),
        Align2::CENTER_CENTER,
        crate::i18n::tr(SIZES.get(res).copied().unwrap_or("1x")),
        theme::body(11.0),
        Tokens::text(),
    );
    icons::paint(&p, Rect::from_center_size(pos2(size_r.right() - 10.0, mid.y), vec2(9.0, 9.0)), Icon::ChevronDown, Tokens::text());
    let size_id = ui.scope_id().with("shot-size-menu");
    if ui.interact(size_r, ui.scope_id().with("shot-size"), Sense::click()).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(size_id, !d.get_temp::<bool>(size_id).unwrap_or(false)));
    }
    if ui.ctx().data(|d| d.get_temp::<bool>(size_id)).unwrap_or(false) {
        let menu = Rect::from_min_size(size_r.left_bottom() + vec2(0.0, 4.0), vec2(110.0, SIZES.len() as f32 * 24.0 + 8.0));
        top.rect_filled(menu, radius(8), theme::c(0x2c2c2e));
        for (i, name) in SIZES.iter().enumerate() {
            let row = Rect::from_min_size(menu.min + vec2(4.0, 4.0 + i as f32 * 24.0), vec2(menu.width() - 8.0, 24.0));
            let resp = ui.interact(row, ui.scope_id().with(("shot-size-row", i)), Sense::click());
            if resp.hovered() {
                top.rect_filled(row, radius(5), Tokens::accent());
            }
            top.text(
                row.left_center() + vec2(22.0, 0.0),
                Align2::LEFT_CENTER,
                crate::i18n::tr(name),
                theme::body(12.0),
                Tokens::text_strong(),
            );
            if i == res {
                top.text(row.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, "✓", theme::body(12.0), Tokens::text_strong());
            }
            if resp.clicked() {
                ws.variants.insert("Resolution".into(), i);
                ui.ctx().data_mut(|d| d.insert_temp(size_id, false));
            }
        }
    }

    // On the right: Generative Render, copy, save, Done.
    let done_g = p.layout_no_wrap(crate::i18n::tr("Done").to_string(), theme::strong(12.0), Tokens::text_strong());
    let done = Rect::from_min_size(pos2(head.right() - 17.0 - done_g.size().x - 16.0, mid.y - 13.0), vec2(done_g.size().x + 16.0, 26.0));
    let save = Rect::from_center_size(pos2(done.left() - 20.0, mid.y), vec2(26.0, 26.0));
    let copy = Rect::from_center_size(pos2(save.center().x - 31.0, mid.y), vec2(26.0, 26.0));
    let gen_g = p.layout_no_wrap(crate::i18n::tr("Generative Render").to_string(), theme::body(12.0), Tokens::text_strong());
    let generate = Rect::from_min_size(pos2(copy.left() - 8.0 - gen_g.size().x - 40.0, mid.y - 13.0), vec2(gen_g.size().x + 40.0, 26.0));
    for (r, key) in [(done, "done"), (save, "save"), (copy, "copy"), (generate, "generate")] {
        let resp = ui.interact(r, ui.scope_id().with(("shot-button", key)), Sense::click());
        p.rect_filled(r, radius(6), if resp.hovered() { theme::c(0x3a3a3c) } else { theme::c(0x2c2c2e) });
        if resp.clicked() {
            match key {
                "done" => ws.screenshotting = false,
                "save" => ws.wants_capture = true,
                "copy" => match ws.copy_screenshot(ui.ctx()) {
                    Ok(()) => ws.toast("Screenshot copied"),
                    Err(e) => ws.toast(format!("Couldn't copy the picture: {e}")),
                },
                _ => ws.ui_action(UiAction::GenerativeRender),
            }
        }
    }
    p.galley(done.center() - done_g.size() / 2.0, done_g, Tokens::text_strong());
    icons::paint(
        &p,
        Rect::from_center_size(pos2(generate.left() + 16.0, mid.y), vec2(16.0, 16.0)),
        Icon::CameraSparkle,
        Tokens::text_strong(),
    );
    p.galley(pos2(generate.left() + 30.0, mid.y - gen_g.size().y / 2.0), gen_g, Tokens::text_strong());
    // Copy: two sheets; save: an arrow down onto a tray.
    let ink = Stroke::new(1.3, Tokens::text_strong());
    let c = copy.center();
    p.rect_stroke(Rect::from_center_size(c + vec2(1.5, 1.5), vec2(8.0, 10.0)), radius(1), ink, StrokeKind::Middle);
    p.add(Shape::line(vec![c + vec2(-4.5, 3.0), c + vec2(-4.5, -5.5), c + vec2(2.5, -5.5)], ink));
    let s = save.center();
    p.line_segment([s + vec2(0.0, -6.0), s + vec2(0.0, 3.0)], ink);
    p.add(Shape::line(vec![s + vec2(-3.5, -0.5), s + vec2(0.0, 3.0), s + vec2(3.5, -0.5)], ink));
    p.line_segment([s + vec2(-5.0, 6.0), s + vec2(5.0, 6.0)], ink);

    // The picture, as it will be taken (worked out again when a switch changes), fitted in the frame.
    let key = ws.shot_key();
    if ws.shot_preview.as_ref().is_none_or(|sp| sp.key != key) {
        // Previewed at the view's own size whatever the chosen size, so a big one doesn't slow the dialog.
        let chosen = ws.variant("Resolution");
        ws.variants.insert("Resolution".into(), 0);
        let shot = ws.capture_image();
        ws.variants.insert("Resolution".into(), chosen);
        match shot {
            Ok((w, h, pixels)) => {
                let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels);
                let texture = ui.ctx().load_texture("screenshot-preview", image, egui::TextureOptions::LINEAR);
                ws.shot_preview = Some(ShotPreview { texture, size: [w, h], key });
            }
            Err(e) => {
                log::warn!("screenshot preview: {e}");
                // Not tried again every frame: the old picture stays until a switch changes.
                if let Some(sp) = &mut ws.shot_preview {
                    sp.key = key;
                }
            }
        }
    }
    let frame = Rect::from_min_max(head.left_bottom() + vec2(17.0, 30.0), panel.right_bottom() - vec2(17.0, 52.0));
    if let Some(sp) = &ws.shot_preview {
        let aspect = sp.size[0] as f32 / sp.size[1].max(1) as f32;
        let fit = if frame.width() / frame.height() > aspect {
            vec2(frame.height() * aspect, frame.height())
        } else {
            vec2(frame.width(), frame.width() / aspect)
        };
        let shown = Rect::from_center_size(frame.center(), fit);
        if ws.settings.shot_transparent {
            // A checkerboard under a see-through picture.
            let step = 10.0;
            let mut y = shown.top();
            let mut row = 0;
            while y < shown.bottom() {
                let mut x = shown.left() + if row % 2 == 0 { 0.0 } else { step };
                while x < shown.right() {
                    p.rect_filled(
                        Rect::from_min_max(pos2(x, y), pos2((x + step).min(shown.right()), (y + step).min(shown.bottom()))),
                        0.0,
                        theme::c(0x3a3a3c),
                    );
                    x += 2.0 * step;
                }
                y += step;
                row += 1;
            }
        }
        p.image(sp.texture.id(), shown, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        p.rect_stroke(shown, 0.0, Stroke::new(1.0, theme::c(0x3a3a3c)), StrokeKind::Outside);
    }
    let (w, h) = ws.shot_px();
    p.text(
        pos2(panel.center().x, panel.bottom() - 30.0),
        Align2::CENTER_CENTER,
        format!("{w} × {h} px"),
        theme::body(10.5),
        Tokens::text_dim(),
    );
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ws.screenshotting = false;
    }
}
