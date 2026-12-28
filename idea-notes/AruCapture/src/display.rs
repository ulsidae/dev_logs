use crate::decoder::decode_jpeg;
use crate::stream::Screen;

use eframe::egui;
use std::sync::mpsc::Receiver;
use std::time::Duration;

pub struct AruCaptureApp {
    receiver: Receiver<(Screen, Vec<u8>)>,
    top_texture: Option<egui::TextureHandle>,
    bottom_texture: Option<egui::TextureHandle>,
    top_frames: u64,
    bottom_frames: u64,
    last_error: Option<String>,
}

impl AruCaptureApp {
    pub fn new(receiver: Receiver<(Screen, Vec<u8>)>) -> Self {
        Self {
            receiver,
            top_texture: None,
            bottom_texture: None,
            top_frames: 0,
            bottom_frames: 0,
            last_error: None,
        }
    }

    fn update_texture(
        ctx: &egui::Context,
        texture: &mut Option<egui::TextureHandle>,
        name: &str,
        jpeg: &[u8],
    ) -> Result<(), String> {
        let image = decode_jpeg(jpeg).map_err(|e| format!("{e:#}"))?;
        let rgba = image.to_rgba8();

        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            rgba.as_raw(),
        );

        match texture {
            Some(tex) => tex.set(color_image, egui::TextureOptions::LINEAR),
            None => {
                *texture = Some(ctx.load_texture(
                    name,
                    color_image,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }

        Ok(())
    }
}

impl eframe::App for AruCaptureApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok((screen, jpeg)) = self.receiver.try_recv() {
            match screen {
                Screen::Top => {
                    match Self::update_texture(ctx, &mut self.top_texture, "top_screen", &jpeg) {
                        Ok(()) => {
                            self.top_frames += 1;
                            self.last_error = None;
                        }
                        Err(err) => {
                            eprintln!("[Decoder] Top: {err}");
                            self.last_error = Some(err);
                        }
                    }
                }
                Screen::Bottom => {
                    match Self::update_texture(ctx, &mut self.bottom_texture, "bottom_screen", &jpeg)
                    {
                        Ok(()) => {
                            self.bottom_frames += 1;
                            self.last_error = None;
                        }
                        Err(err) => {
                            eprintln!("[Decoder] Bottom: {err}");
                            self.last_error = Some(err);
                        }
                    }
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("AruCapture");
            ui.label("Nintendo 3DS Remote Play");
            ui.separator();

            if let Some(err) = &self.last_error {
                ui.colored_label(egui::Color32::RED, format!("Decode error: {err}"));
            }

            ui.label(format!("Top screen: {} frames", self.top_frames));
            if let Some(texture) = &self.top_texture {
                ui.add(
                    egui::Image::new(texture)
                        .fit_to_exact_size(egui::vec2(400.0, 240.0)),
                );
            } else {
                ui.label("Waiting for top screen...");
            }

            ui.separator();

            ui.label(format!("Bottom screen: {} frames", self.bottom_frames));
            if let Some(texture) = &self.bottom_texture {
                ui.horizontal(|ui| {
                    ui.add_space(40.0);
                    ui.add(
                        egui::Image::new(texture)
                            .fit_to_exact_size(egui::vec2(320.0, 240.0)),
                    );
                });
            } else {
                ui.label("Waiting for bottom screen...");
            }
        });

        ctx.request_repaint_after(Duration::from_millis(16));
    }
}
