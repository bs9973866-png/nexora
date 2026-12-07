use eframe::egui;
use std::{path::PathBuf, sync::mpsc::{self, Receiver}};
use nexora_launcher::{config::Settings, install, profile::ProfileStore, skins::{Skin, SkinModel}, versions::{self, VersionEntry}};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("NEXORA Launcher"),
        ..Default::default()
    };
    eframe::run_native("NEXORA Launcher", options, Box::new(|cc| {
        configure_style(&cc.egui_ctx);
        Ok(Box::new(NexoraApp::new()))
    }))
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = egui::Color32::from_rgb(8, 8, 10);
    style.visuals.window_fill = egui::Color32::from_rgb(14, 14, 17);
    style.visuals.extreme_bg_color = egui::Color32::from_rgb(4, 4, 5);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(24, 24, 28);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(42, 42, 48);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(58, 58, 65);
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(105, 105, 115);
    style.spacing.item_spacing = egui::vec2(12.0, 12.0);
    
    ctx.set_style(style);
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Page { #[default] Home, Accounts, Skins, Versions, Settings }

struct NexoraApp {
    page: Page,
    settings: Settings,
    profiles: ProfileStore,
    profile_name: String,
    status: String,
    versions: Vec<VersionEntry>,
    latest_release: String,
    selected_version: String,
    version_rx: Option<Receiver<anyhow::Result<versions::VersionManifest>>>,
    loading_versions: bool,
    skin_texture: Option<egui::TextureHandle>,
    skin_name: String,
    skin_model: SkinModel,
    skin_path: Option<PathBuf>,
    install_rx: Option<Receiver<Result<PathBuf, String>>>,
    installing: bool,
}
impl NexoraApp {
    fn new() -> Self {
        let settings = Settings::load().unwrap_or_default();
        let root = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")).join("NEXORA");
        let profiles = ProfileStore::load(&ProfileStore::default_path(&root)).unwrap_or_default();
        Self { page: Page::Home, settings, profiles, profile_name: String::new(),
            status: "Готов к работе".into(), versions: Vec::new(), latest_release: String::new(),
            selected_version: String::new(), version_rx: None, loading_versions: false,
            skin_texture: None, skin_name: String::new(), skin_model: SkinModel::Classic, skin_path: None,
            install_rx: None, installing: false }
    }
    fn profiles_path() -> PathBuf {
        dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")).join("NEXORA").join("profiles.json")
    }
    fn save_profiles(&mut self) {
        match self.profiles.save(&Self::profiles_path()) {
            Ok(()) => self.status = "Профили сохранены".into(),
            Err(e) => self.status = format!("Ошибка сохранения профилей: {e}"),
        }
    }
    fn start_manifest_load(&mut self) {
        if self.loading_versions { return; }
        let (tx, rx) = mpsc::channel();
        self.version_rx = Some(rx);
        self.loading_versions = true;
        self.status = "Загружаю официальный список версий Minecraft…".into();
        std::thread::spawn(move || { let _ = tx.send(versions::fetch_manifest()); });
    }
    fn start_install(&mut self) {
        if self.installing { return; }
        let Some(entry) = self.versions.iter().find(|v| v.id == self.selected_version).cloned() else { self.status = "Сначала выбери версию".into(); return; };
        let game_dir = self.settings.game_directory.clone();
        let (tx, rx) = mpsc::channel();
        self.install_rx = Some(rx); self.installing = true;
        self.status = format!("Скачиваю Minecraft {}…", entry.id);
        std::thread::spawn(move || {
            let result = install::install_client_jar(&entry.id, &entry.url, &game_dir)
                .map_err(|e| e.to_string());
            let _ = tx.send(result);
        });
    }
    fn poll_install(&mut self) {
        let result = self.install_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = result {
            self.installing = false; self.install_rx = None;
            self.status = match result { Ok(path) => format!("Клиент загружен: {}", path.display()), Err(e) => format!("Ошибка установки: {e}") };
        }
    }
    fn poll_manifest(&mut self) {
        let result = self.version_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = result {
            self.loading_versions = false;
            self.version_rx = None;
            match result {
                Ok(manifest) => {
                    self.latest_release = manifest.latest.release;
                    self.selected_version = self.latest_release.clone();
                    self.versions = manifest.versions;
                    self.status = format!("Загружено версий: {}", self.versions.len());
                }
                Err(e) => self.status = format!("Не удалось загрузить версии: {e}"),
            }
        }
    }
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("ДОБРО ПОЖАЛОВАТЬ В NEXORA").size(11.0).strong().color(egui::Color32::GRAY));
        ui.add_space(8.0);
        ui.heading(egui::RichText::new("Твоя игра. Твои правила.").size(34.0).strong());
        ui.label(egui::RichText::new("Minecraft Launcher нового поколения").size(15.0).color(egui::Color32::GRAY));
        ui.add_space(28.0);
        egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(17,17,20))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(43,43,48)))
            .rounding(egui::Rounding::same(20.0)).inner_margin(egui::Margin::same(24.0)).show(ui, |ui| {
                ui.set_min_height(230.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(22.0);
                    ui.label(egui::RichText::new("N").size(72.0).strong());
                    ui.label(egui::RichText::new("МИР MINECRAFT ЖДЁТ").size(12.0).strong());
                    ui.label(egui::RichText::new("Выбери профиль и версию игры").color(egui::Color32::GRAY));
                    ui.add_space(16.0);
                    ui.add_enabled(false, egui::Button::new("▶   ЗАПУСК СКОРО").min_size(egui::vec2(190.0, 46.0)));
                    ui.label(egui::RichText::new("Запуск игры будет включён после реализации установщика и аргументов запуска").size(10.0).color(egui::Color32::DARK_GRAY));
                });
            });
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            info_card(ui, "ПРОФИЛЬ", self.profiles.selected().map(|p| p.name.as_str()).unwrap_or("Не выбран"));
            info_card(ui, "ВЕРСИЯ", if self.selected_version.is_empty() { "Не загружена" } else { &self.selected_version });
            info_card(ui, "СОСТОЯНИЕ", "Dev build");
        });
    }
    fn accounts(&mut self, ui: &mut egui::Ui) {
        page_title(ui, "Аккаунты", "Локальные профили доступны уже сейчас. Онлайн OAuth будет добавлен отдельно.");
        ui.horizontal(|ui| {
            ui.label("Имя игрока");
            ui.text_edit_singleline(&mut self.profile_name);
            if ui.button("＋ Создать офлайн-профиль").clicked() {
                match self.profiles.add_offline(&self.profile_name) {
                    Ok(_) => { self.profile_name.clear(); self.save_profiles(); }
                    Err(e) => self.status = e.to_string(),
                }
            }
        });
        ui.add_space(12.0);
        let mut remove = None;
        let profiles = self.profiles.profiles.clone();
        for profile in &profiles {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&profile.name).strong());
                ui.label(egui::RichText::new("OFFLINE").size(10.0).color(egui::Color32::GRAY));
                if Some(profile.id) == self.profiles.selected { ui.label("✓ Активен"); }
                if ui.button("Выбрать").clicked() { self.profiles.selected = Some(profile.id); self.save_profiles(); }
                if ui.button("Удалить").clicked() { remove = Some(profile.id); }
            });
        }
        if let Some(id) = remove { self.profiles.remove(id); self.save_profiles(); }
        ui.add_space(16.0);
        ui.label(egui::RichText::new("Microsoft и Ely.by: подключение ещё не реализовано. Офлайн-профиль не является лицензией Minecraft и подходит только для локальной игры или серверов offline-mode.").color(egui::Color32::LIGHT_GRAY));
    }
    fn versions_page(&mut self, ui: &mut egui::Ui) {
        page_title(ui, "Версии Minecraft", "Список загружается из официального манифеста Mojang.");
        if ui.add_enabled(!self.loading_versions, egui::Button::new(if self.loading_versions { "Загрузка…" } else { "↻ Загрузить список версий" })).clicked() { self.start_manifest_load(); }
        if !self.latest_release.is_empty() { ui.label(format!("Последний релиз: {}", self.latest_release)); }
        egui::ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
            for version in self.versions.iter().take(150) {
                ui.horizontal(|ui| {
                    let selected = self.selected_version == version.id;
                    if ui.selectable_label(selected, &version.id).clicked() { self.selected_version = version.id.clone(); }
                    ui.label(egui::RichText::new(&version.kind).size(11.0).color(egui::Color32::GRAY));
                    ui.label(egui::RichText::new(&version.release_time).size(10.0).color(egui::Color32::DARK_GRAY));
                });
            }
        });
        ui.add_space(12.0);
        if ui.add_enabled(!self.installing && !self.selected_version.is_empty(), egui::Button::new(if self.installing { "Загрузка клиента…" } else { "↓ Скачать клиент выбранной версии" })).clicked() { self.start_install(); }
        ui.label("На этом этапе загружается и проверяется официальный client.jar. Библиотеки, assets и natives пока не устанавливаются.");
    }
    fn skins_page(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        page_title(ui, "Скины", "Импортируй PNG-скин Minecraft и проверь его текстуру.");
        ui.horizontal(|ui| {
            ui.label("Модель игрока:");
            ui.selectable_value(&mut self.skin_model, SkinModel::Classic, "Classic (широкие руки)");
            ui.selectable_value(&mut self.skin_model, SkinModel::Slim, "Slim (тонкие руки)");
        });
        if ui.button("＋ Импортировать PNG").clicked() {
            if let Some(path) = rfd::FileDialog::new().add_filter("Minecraft skin PNG", &["png"]).pick_file() {
                let folder = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")).join("NEXORA").join("skins");
                match Skin::import(&path, &folder, self.skin_model) {
                    Ok(skin) => match Skin::load_texture(ctx, &skin.path) {
                        Ok(texture) => { self.skin_name = skin.name; self.skin_path = Some(skin.path); self.skin_texture = Some(texture); self.status = "Скин успешно импортирован".into(); }
                        Err(e) => self.status = format!("Не удалось открыть текстуру: {e}"),
                    },
                    Err(e) => self.status = format!("Ошибка импорта: {e}"),
                }
            }
        }
        ui.add_space(18.0);
        if let Some(texture) = &self.skin_texture {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&self.skin_name).strong().size(18.0));
                    ui.label("Текстура Minecraft • nearest-neighbor");
                    ui.add_space(8.0);
                    ui.image((texture.id(), egui::vec2(256.0, 256.0)));
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label("Предпросмотр UV-текстуры");
                    ui.label("Это развёртка PNG, а не 3D-модель персонажа.");
                    if let Some(path) = &self.skin_path { ui.label(path.display().to_string()); }
                });
            });
        } else {
            ui.label("Пока нет импортированного скина. Поддерживаются PNG 64×64 и legacy 64×32.");
        }
    }
    fn settings_page(&mut self, ui: &mut egui::Ui) {
        page_title(ui, "Настройки", "Базовые параметры лаунчера.");
        ui.label("Папка Minecraft");
        ui.horizontal(|ui| {
            ui.label(self.settings.game_directory.display().to_string());
            if ui.button("Выбрать папку").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.settings.game_directory = path;
                }
            }
            if ui.button("По умолчанию").clicked() {
                self.settings.game_directory = Settings::default().game_directory;
            }
        });
        ui.add_space(12.0);
        ui.label("Путь к Java (необязательно; оставь пустым для системной Java)");
        let mut java_path = self.settings.java_path.as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut java_path).desired_width(420.0));
            if ui.button("Обзор").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    java_path = path.display().to_string();
                }
            }
        });
        self.settings.java_path = if java_path.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(java_path.trim()))
        };
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label("Минимум RAM (МБ)");
            ui.add(egui::DragValue::new(&mut self.settings.min_memory_mb).range(256..=65536));
            ui.label("Максимум RAM (МБ)");
            ui.add(egui::DragValue::new(&mut self.settings.max_memory_mb).range(256..=65536));
        });
        ui.horizontal(|ui| {
            ui.label("Ширина");
            ui.add(egui::DragValue::new(&mut self.settings.width).range(640..=7680));
            ui.label("Высота");
            ui.add(egui::DragValue::new(&mut self.settings.height).range(480..=4320));
        });
        ui.checkbox(&mut self.settings.close_on_launch, "Закрывать лаунчер после запуска игры");
        if ui.button("Сохранить настройки").clicked() {
            self.settings.validate();
            self.status = match self.settings.save() { Ok(()) => "Настройки сохранены".into(), Err(e) => format!("Ошибка: {e}") };
        }
    }
}
impl eframe::App for NexoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_manifest();
        self.poll_install();
        if self.loading_versions || self.installing { ctx.request_repaint_after(std::time::Duration::from_millis(150)); }
        egui::SidePanel::left("sidebar").exact_width(218.0)
            .frame(egui::Frame::side_top_panel(&ctx.style()).fill(egui::Color32::from_rgb(10,10,12)).inner_margin(egui::Margin::same(18.0)))
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("N").size(34.0).strong());
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("NEXORA").size(19.0).strong());
                        ui.label(egui::RichText::new("MINECRAFT LAUNCHER").size(9.0).color(egui::Color32::GRAY));
                    });
                });
                ui.add_space(34.0);
                nav_item(ui,"⌂","Главная",Page::Home,&mut self.page);
                nav_item(ui,"◎","Аккаунты",Page::Accounts,&mut self.page);
                nav_item(ui,"◇","Скины",Page::Skins,&mut self.page);
                nav_item(ui,"▦","Версии",Page::Versions,&mut self.page);
                nav_item(ui,"⚙","Настройки",Page::Settings,&mut self.page);
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.separator();
                    ui.label(egui::RichText::new(&self.status).size(10.0).color(egui::Color32::GRAY));
                    ui.label(egui::RichText::new("NEXORA • DEV BUILD").size(10.0).color(egui::Color32::DARK_GRAY));
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(30.0))).show(ctx, |ui| {
            match self.page {
                Page::Home => self.home(ui),
                Page::Accounts => self.accounts(ui),
                Page::Skins => self.skins_page(ctx, ui),
                Page::Versions => self.versions_page(ui),
                Page::Settings => self.settings_page(ui),
            }
        });
    }
}
fn page_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.heading(egui::RichText::new(title).size(30.0).strong());
    ui.add_space(8.0);
    ui.label(egui::RichText::new(subtitle).size(14.0).color(egui::Color32::GRAY));
    ui.add_space(22.0);
}
fn nav_item(ui: &mut egui::Ui, icon: &str, title: &str, page: Page, selected: &mut Page) {
    let active = *selected == page;
    let fill = if active { egui::Color32::from_rgb(35,35,40) } else { egui::Color32::TRANSPARENT };
    let color = if active { egui::Color32::WHITE } else { egui::Color32::from_rgb(155,155,163) };
    let response = egui::Frame::none().fill(fill).corner_radius(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(12.0,11.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icon).size(17.0).color(color));
                ui.label(egui::RichText::new(title).size(13.0).color(color).strong());
            });
        }).response.interact(egui::Sense::click());
    if response.clicked() { *selected = page; }
    ui.add_space(4.0);
}
fn info_card(ui: &mut egui::Ui, label: &str, value: &str) {
    egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(17,17,20))
        .stroke(egui::Stroke::new(1.0,egui::Color32::from_rgb(43,43,48)))
        .corner_radius(egui::Rounding::same(12.0)).inner_margin(egui::Margin::same(14.0)).show(ui, |ui| {
            ui.set_min_width(150.0);
            ui.label(egui::RichText::new(label).size(9.0).strong().color(egui::Color32::GRAY));
            ui.add_space(5.0);
            ui.label(egui::RichText::new(value).size(13.0).strong());
        });
}
