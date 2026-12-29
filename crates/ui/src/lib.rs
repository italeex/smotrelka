//! Desktop viewer (egui/eframe): shows a photo with object boxes, polygon masks
//! and OCR boxes overlaid, plus the text side panel from the vision result.

use std::sync::mpsc::Receiver;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, ColorImage, Context, DroppedFileHandle, FontId, Pos2, Rect, RichText,
    Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, vec2,
};
use vision_core::{Backend, DescribeOptions, Frame, Object, VisionResult};

const PALETTE: [Color32; 8] = [
    Color32::from_rgb(255, 90, 90),
    Color32::from_rgb(90, 200, 255),
    Color32::from_rgb(120, 230, 120),
    Color32::from_rgb(255, 200, 70),
    Color32::from_rgb(220, 130, 255),
    Color32::from_rgb(255, 140, 60),
    Color32::from_rgb(90, 240, 220),
    Color32::from_rgb(250, 120, 190),
];

type RunOutcome = Result<VisionResult, String>;

/// Launch the viewer. `initial` is the result of the first describe pass.
pub fn run(
    title: String,
    frame: Frame,
    backend: Arc<dyn Backend + Send + Sync>,
    opts: DescribeOptions,
    initial: Result<(VisionResult, f64), String>,
) -> Result<(), String> {
    let (result, elapsed_ms) = match initial {
        Ok((r, ms)) => (Some(r), ms),
        Err(_) => (None, 0.0),
    };
    let app = UiApp {
        title,
        frame,
        backend,
        opts,
        result,
        error: None,
        elapsed_ms,
        texture: None,
        show_masks: true,
        show_boxes: true,
        show_text: true,
        rx: None,
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_title("aivision"),
        ..Default::default()
    };
    eframe::run_native(
        "aivision",
        native,
        Box::new(move |_cc| Ok(Box::new(app))),
    )
    .map_err(|e| e.to_string())
}

struct UiApp {
    title: String,
    frame: Frame,
    backend: Arc<dyn Backend + Send + Sync>,
    opts: DescribeOptions,
    result: Option<VisionResult>,
    error: Option<String>,
    elapsed_ms: f64,
    texture: Option<TextureHandle>,
    show_masks: bool,
    show_boxes: bool,
    show_text: bool,
    rx: Option<Receiver<(RunOutcome, f64)>>,
}

fn to_image(frame: &Frame) -> ColorImage {
    ColorImage::from_rgb(
        [frame.width as usize, frame.height as usize],
        &frame.rgb,
    )
}

/// Map a 0..1000 model coordinate into screen space inside `img`.
fn map_pt(img: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(
        img.left() + x / 1000.0 * img.width(),
        img.top() + y / 1000.0 * img.height(),
    )
}

fn map_rect(img: Rect, x1: i32, y1: i32, x2: i32, y2: i32) -> Rect {
    Rect::from_two_pos(
        map_pt(img, x1 as f32, y1 as f32),
        map_pt(img, x2 as f32, y2 as f32),
    )
}

impl UiApp {
    fn handle_dropped(&mut self, ctx: &Context, files: Vec<DroppedFileHandle>) {
        let mut last_error = None;
        for file in files {
            let path = file.path();
            let label = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("dropped image")
                .to_string();
            let decoded = if path.as_os_str().is_empty() {
                file.bytes().and_then(|bytes| {
                    vision_sources::load_image_bytes(&bytes, &label).map_err(|e| e.to_string())
                })
            } else {
                vision_sources::load_image_frame(path).map_err(|e| e.to_string())
            };
            match decoded {
                Ok(frame) => {
                    self.title = label;
                    self.frame = frame;
                    self.texture = None;
                    self.result = None;
                    self.error = None;
                    self.elapsed_ms = 0.0;
                    self.rx = None;
                    self.start_rerun(ctx);
                    return;
                }
                Err(e) => last_error = Some(e),
            }
        }
        self.error = Some(format!("drop: {}", last_error.unwrap_or_else(|| "no file".into())));
    }

    fn start_rerun(&mut self, ctx: &Context) {
        if self.rx.is_some() {
            return;
        }
        let backend = self.backend.clone();
        let frame = self.frame.clone();
        let opts = self.opts.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let started = std::time::Instant::now();
            let outcome = backend.describe(&frame, &opts).map_err(|e| e.to_string());
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            let _ = tx.send((outcome, ms));
            ctx.request_repaint();
        });
    }

    fn poll_rerun(&mut self) {
        let Some(rx) = &self.rx else { return };
        match rx.try_recv() {
            Ok((Ok(result), ms)) => {
                self.result = Some(result);
                self.elapsed_ms = ms;
                self.error = None;
                self.rx = None;
            }
            Ok((Err(e), _)) => {
                self.error = Some(e);
                self.rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.error = Some("describe worker stopped".into());
                self.rx = None;
            }
        }
    }

    fn draw_overlays(&self, painter: &egui::Painter, img: Rect, result: &VisionResult) {
        if self.show_masks {
            for (idx, obj) in result.objects.iter().enumerate() {
                let Some(value) = &obj.mask else { continue };
                let Some(polys) = value.as_array() else { continue };
                let color = PALETTE[idx % PALETTE.len()];
                for poly in polys {
                    let Some(nums) = poly.as_array() else { continue };
                    let mut pts: Vec<Pos2> = Vec::new();
                    let mut it = nums.iter().filter_map(|v| v.as_f64());
                    while let (Some(x), Some(y)) = (it.next(), it.next()) {
                        pts.push(map_pt(img, x as f32, y as f32));
                    }
                    if pts.len() >= 2 {
                        pts.push(pts[0]);
                        let fill = Color32::from_rgba_unmultiplied(
                            color.r(),
                            color.g(),
                            color.b(),
                            40,
                        );
                        painter.add(Shape::convex_polygon(pts.clone(), fill, Stroke::new(1.0, color)));
                        painter.add(Shape::line(pts, Stroke::new(1.5, color)));
                    }
                }
            }
        }
        if self.show_boxes {
            for (idx, obj) in result.objects.iter().enumerate() {
                self.draw_object(painter, img, obj, idx);
            }
        }
        if self.show_text {
            for t in &result.text {
                let Some(b) = t.bbox else { continue };
                let r = map_rect(img, b.x1, b.y1, b.x2, b.y2);
                painter.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(1.5, Color32::from_rgb(255, 230, 80)),
                    StrokeKind::Inside,
                );
                painter.text(
                    r.left_top() + vec2(0.0, -2.0),
                    Align2::LEFT_BOTTOM,
                    format!("{} {:.2}", t.text, t.score),
                    FontId::proportional(14.0),
                    Color32::from_rgb(255, 240, 140),
                );
            }
        }
    }

    fn draw_object(&self, painter: &egui::Painter, img: Rect, obj: &Object, idx: usize) {
        let Some(b) = obj.bbox else { return };
        let r = map_rect(img, b.x1, b.y1, b.x2, b.y2);
        let color = PALETTE[idx % PALETTE.len()];
        painter.rect_stroke(r, 2.0, Stroke::new(2.0, color), StrokeKind::Inside);
        let label = format!("#{} {} {:.2}", obj.id, obj.name, obj.score);
        let galley =
            painter.layout_no_wrap(label, FontId::proportional(14.0), Color32::BLACK);
        let pad = vec2(4.0, 2.0);
        let size = galley.size() + pad * 2.0;
        let mut pos = r.left_top() - vec2(0.0, size.y);
        if pos.y < img.top() {
            pos.y = r.left_top().y;
        }
        let bg = Rect::from_min_size(pos, size);
        painter.rect_filled(bg, 2.0, color);
        painter.galley(pos + pad, galley, Color32::BLACK);
    }
}

impl eframe::App for UiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_rerun();
        if self.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            self.handle_dropped(&ctx, dropped);
        }
        let hovered = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if ui.input(|i| i.key_pressed(egui::Key::R)) {
            self.start_rerun(&ctx);
        }

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.title).strong());
                if ui.button("Re-run (R)").clicked() {
                    self.start_rerun(&ctx);
                }
                ui.checkbox(&mut self.show_boxes, "Boxes");
                ui.checkbox(&mut self.show_masks, "Masks");
                ui.checkbox(&mut self.show_text, "Text");
                if self.rx.is_some() {
                    ui.spinner();
                    ui.label("running...");
                } else {
                    ui.label(format!("{:.0} ms", self.elapsed_ms));
                }
                ui.separator();
                ui.label("Drop a file or image to analyze");
            });
        });

        egui::Panel::right("panel")
            .resizable(true)
            .default_size(360.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(err) = &self.error {
                        ui.colored_label(Color32::from_rgb(255, 120, 120), err);
                    }
                    let Some(r) = &self.result else {
                        ui.label("no result yet");
                        return;
                    };
                    if let Some(scene) = &r.scene {
                        ui.heading("Scene");
                        ui.label(
                            serde_json_like(scene),
                        );
                    }
                    if !r.objects.is_empty() {
                        ui.heading("Objects");
                        for (idx, o) in r.objects.iter().enumerate() {
                            let color = PALETTE[idx % PALETTE.len()];
                            ui.colored_label(
                                color,
                                format!("#{} {}  {:.2}", o.id, o.name, o.score),
                            );
                        }
                    }
                    if !r.text.is_empty() {
                        ui.heading("Text");
                        for t in &r.text {
                            ui.label(format!("{}  ({:.2})", t.text, t.score));
                        }
                    }
                    if !r.relations.is_empty() {
                        ui.heading("Relations");
                        for rel in &r.relations {
                            ui.label(serde_json_like(rel));
                        }
                    }
                    if let Some(reasoning) = &r.reasoning {
                        ui.heading("Reasoning");
                        ui.label(reasoning);
                    }
                    if let Some(form) = &r.form {
                        ui.heading("Form");
                        ui.label(serde_json_like(form));
                    }
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            if self.texture.is_none() {
                let img = to_image(&self.frame);
                self.texture =
                    Some(ctx.load_texture("frame", img, TextureOptions::LINEAR));
            }
            let avail = ui.available_size();
            let (rect, _resp) = ui.allocate_exact_size(avail, Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 0.0, Color32::from_rgb(24, 24, 28));

            let (fw, fh) = (self.frame.width as f32, self.frame.height as f32);
            let scale = (rect.width() / fw).min(rect.height() / fh).max(0.01);
            let size = vec2(fw * scale, fh * scale);
            let img = Rect::from_center_size(rect.center(), size);
            if let Some(tex) = &self.texture {
                painter.image(
                    tex.id(),
                    img,
                    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            if let Some(r) = &self.result {
                self.draw_overlays(&painter, img, r);
            }
            if hovered {
                painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(20, 30, 45, 200));
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "Drop image to analyze",
                    FontId::proportional(28.0),
                    Color32::WHITE,
                );
            }
        });
    }
}

/// Compact one-line rendering of an arbitrary JSON value for the side panel.
fn serde_json_like(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
