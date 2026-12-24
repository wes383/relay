use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

use iced::{Element, Size, Subscription, Task, window};

use super::png_io::{CaptureRecord, encode_png, write_manifest};
use super::scene::build_scene_app;
use crate::app::{Message, RelayApp};
use crate::logic::screenshot::{SceneSpec, ScreenshotOptions, locale_tag};

#[derive(Debug, Clone)]
pub enum ScreenshotMessage {
    Inner(Message),
    WindowResized(window::Id, Size),
    FrameTick,
    Tick,
    Captured(window::Screenshot),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarnessPhase {
    WaitingForWindow { ticks: u32 },
    WaitingForSize { ticks: u32 },
    Settling { remaining: u32 },
    Capturing,
    Done,
}

pub struct ScreenshotApp {
    app: RelayApp,
    options: ScreenshotOptions,
    scene_index: usize,
    phase: HarnessPhase,
    window_id: Option<window::Id>,
    records: Vec<CaptureRecord>,
    errors: Vec<String>,
    exit_code: Arc<AtomicI32>,
}

impl ScreenshotApp {
    pub fn boot(
        options: ScreenshotOptions,
        exit_code: Arc<AtomicI32>,
    ) -> (Self, Task<ScreenshotMessage>) {
        let (app, boot_task) = build_scene_app(&options.scenes[0], &options.today);
        let app = Self {
            app,
            options,
            scene_index: 0,
            phase: HarnessPhase::WaitingForWindow { ticks: 0 },
            window_id: None,
            records: Vec::new(),
            errors: Vec::new(),
            exit_code,
        };
        (app, boot_task.map(ScreenshotMessage::Inner))
    }

    pub fn view(&self) -> Element<'_, ScreenshotMessage> {
        self.app.view().map(ScreenshotMessage::Inner)
    }

    pub fn theme(&self) -> iced::Theme {
        self.app.theme()
    }

    pub fn subscription(&self) -> Subscription<ScreenshotMessage> {
        Subscription::batch([
            window::resize_events().map(|(id, size)| ScreenshotMessage::WindowResized(id, size)),
            super::super::frames::subscription().map(|_| ScreenshotMessage::FrameTick),
            iced::time::every(Duration::from_millis(100)).map(|_| ScreenshotMessage::Tick),
        ])
    }

    pub fn update(&mut self, message: ScreenshotMessage) -> Task<ScreenshotMessage> {
        match message {
            ScreenshotMessage::Inner(inner) => {
                if matches!(
                    inner,
                    Message::SystemTheme(_)
                        | Message::TodayTimer
                        | Message::CalendarNowTick
                        | Message::CloseRequested
                ) {
                    return Task::none();
                }
                self.app.update(inner).map(ScreenshotMessage::Inner)
            }
            ScreenshotMessage::WindowResized(id, size) => {
                self.window_id = Some(id);
                self.app
                    .update(Message::WindowResized(size))
                    .map(ScreenshotMessage::Inner)
            }
            ScreenshotMessage::FrameTick => self
                .app
                .update(Message::FrameTick)
                .map(ScreenshotMessage::Inner),
            ScreenshotMessage::Tick => self.on_tick(),
            ScreenshotMessage::Captured(shot) => self.on_captured(shot),
        }
    }

    fn on_tick(&mut self) -> Task<ScreenshotMessage> {
        let Some(window_id) = self.window_id else {
            if let HarnessPhase::WaitingForWindow { ticks } = self.phase {
                if ticks > 100 {
                    self.errors
                        .push("timed out waiting for window id".to_owned());
                    return self.finish();
                }
                self.phase = HarnessPhase::WaitingForWindow { ticks: ticks + 1 };
            }
            return Task::none();
        };
        let target = self.current_target_size();

        match self.phase {
            HarnessPhase::WaitingForWindow { .. } => {
                self.phase = HarnessPhase::WaitingForSize { ticks: 0 };
                window::resize(window_id, target)
            }
            HarnessPhase::WaitingForSize { ticks } => {
                let width_ok = (self.app.window_width() - target.width).abs() <= 1.0;
                let height_ok = (self.app.window_height() - target.height).abs() <= 1.0;
                if width_ok && height_ok {
                    self.phase = HarnessPhase::Settling {
                        remaining: self.options.settle_ticks,
                    };
                    return Task::none();
                }
                if ticks >= 45 {
                    self.errors.push(format!(
                        "scene {}: inner size mismatch expected {}x{}, got {}x{}",
                        self.current_scene().id,
                        target.width as u32,
                        target.height as u32,
                        self.app.window_width().round(),
                        self.app.window_height().round()
                    ));
                    return self.advance_scene();
                }
                self.phase = HarnessPhase::WaitingForSize { ticks: ticks + 1 };
                if ticks % 3 == 0 {
                    window::resize(window_id, target)
                } else {
                    Task::none()
                }
            }
            HarnessPhase::Settling { remaining } => {
                let _ = self.app.update(Message::FrameTick);
                if remaining <= 1 {
                    self.phase = HarnessPhase::Capturing;
                    window::screenshot(window_id).map(ScreenshotMessage::Captured)
                } else {
                    self.phase = HarnessPhase::Settling {
                        remaining: remaining - 1,
                    };
                    Task::none()
                }
            }
            HarnessPhase::Capturing | HarnessPhase::Done => Task::none(),
        }
    }

    fn on_captured(&mut self, shot: window::Screenshot) -> Task<ScreenshotMessage> {
        let scene = self.current_scene().clone();
        let scale = shot.scale_factor.max(0.01);
        let logical_w = shot.size.width as f32 / scale;
        let logical_h = shot.size.height as f32 / scale;
        let size_matches = (logical_w - scene.width as f32).abs() <= 1.5
            && (logical_h - scene.height as f32).abs() <= 1.5;

        if !size_matches {
            self.errors.push(format!(
                "scene {}: screenshot logical size {:.1}x{:.1} does not match {}x{} (scale {scale})",
                scene.id, logical_w, logical_h, scene.width, scene.height
            ));
            return self.advance_scene();
        }

        match encode_png(&shot.rgba, shot.size.width, shot.size.height) {
            Ok(bytes) => {
                let path = self.options.output_dir.join(&scene.file_name);
                let write_result = std::fs::create_dir_all(&self.options.output_dir)
                    .and_then(|()| std::fs::write(&path, &bytes));
                match write_result {
                    Ok(()) => {
                        println!(
                            "[screenshot] wrote {} ({}x{} physical px, scale {:.2})",
                            path.display(),
                            shot.size.width,
                            shot.size.height,
                            scale
                        );
                        self.records.push(CaptureRecord {
                            scene: scene.id,
                            file: scene.file_name,
                            logical_width: scene.width,
                            logical_height: scene.height,
                            physical_width: shot.size.width,
                            physical_height: shot.size.height,
                            scale_factor: scale,
                            today: self.options.today.clone(),
                            locale: locale_tag(scene.locale).to_owned(),
                            dark: scene.dark,
                            bytes: bytes.len(),
                        });
                    }
                    Err(error) => self
                        .errors
                        .push(format!("cannot write {}: {error}", path.display())),
                }
            }
            Err(error) => self.errors.push(format!("scene {}: {error}", scene.id)),
        }
        self.advance_scene()
    }

    fn advance_scene(&mut self) -> Task<ScreenshotMessage> {
        self.scene_index += 1;
        if self.scene_index >= self.options.scenes.len() {
            return self.finish();
        }
        let (app, _) = build_scene_app(&self.options.scenes[self.scene_index], &self.options.today);
        self.app = app;
        self.phase = HarnessPhase::WaitingForSize { ticks: 0 };
        match self.window_id {
            Some(id) => window::resize(id, self.current_target_size()),
            None => Task::none(),
        }
    }

    fn finish(&mut self) -> Task<ScreenshotMessage> {
        self.phase = HarnessPhase::Done;
        if let Err(error) = write_manifest(
            &self.options.output_dir,
            &self.options.today,
            &self.records,
            &self.errors,
        ) {
            eprintln!("[screenshot] {error}");
            self.exit_code.store(1, Ordering::SeqCst);
        }
        for error in &self.errors {
            eprintln!("[screenshot] error: {error}");
        }
        if !self.errors.is_empty() {
            self.exit_code.store(1, Ordering::SeqCst);
        }
        iced::exit()
    }

    fn current_scene(&self) -> &SceneSpec {
        &self.options.scenes[self.scene_index.min(self.options.scenes.len() - 1)]
    }

    fn current_target_size(&self) -> Size {
        let scene = self.current_scene();
        Size::new(scene.width as f32, scene.height as f32)
    }
}
