use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("NEXORA Launcher"),
        ..Default::default()
    };

    eframe::run_native(
        "NEXORA Launcher",
        options,
        Box::new(|cc| {
            configure_style(&cc.egui_ctx);
            Ok(Box::new(NexoraApp::default()))
        }),
    )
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
    style.visuals.window_corner_radius = egui::CornerRadius::same(18);
    ctx.set_style(style);
}

#[derive(Default)]
struct NexoraApp {
    selected_page: Page,
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Page {
    #[default]
    Home,
    Accounts,
    Skins,
    Versions,
    Settings,
}

impl eframe::App for NexoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("sidebar")
            .exact_width(218.0)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .fill(egui::Color32::from_rgb(10, 10, 12))
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("N")
                            .size(34.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("NEXORA").size(19.0).strong());
                        ui.label(
                            egui::RichText::new("MINECRAFT LAUNCHER")
                                .size(9.0)
                                .color(egui::Color32::GRAY),
                        );
                    });
                });
                ui.add_space(34.0);
                nav_item(ui, "⌂", "Главная", Page::Home, &mut self.selected_page);
                nav_item(ui, "◎", "Аккаунты", Page::Accounts, &mut self.selected_page);
                nav_item(ui, "◇", "Скины", Page::Skins, &mut self.selected_page);
                nav_item(ui, "▦", "Версии", Page::Versions, &mut self.selected_page);
                nav_item(ui, "⚙", "Настройки", Page::Settings, &mut self.selected_page);
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.separator();
                    ui.label(
                        egui::RichText::new("NEXORA • DEV BUILD")
                            .size(10.0)
                            .color(egui::Color32::DARK_GRAY),
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(30)))
            .show(ctx, |ui| {
                match self.selected_page {
                    Page::Home => self.home(ui),
                    Page::Accounts => placeholder_page(ui, "Аккаунты", "Здесь появится вход через Microsoft и Ely.by."),
                    Page::Skins => placeholder_page(ui, "Скины", "Локальные скины, импорт файлов и предпросмотр персонажа."),
                    Page::Versions => placeholder_page(ui, "Версии игры", "Управление версиями Minecraft и установками."),
                    Page::Settings => placeholder_page(ui, "Настройки", "Java, память, аргументы запуска и папка игры."),
                }
            });
    }
}

impl NexoraApp {
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("ДОБРО ПОЖАЛОВАТЬ В NEXORA")
                .size(11.0)
                .strong()
                .color(egui::Color32::GRAY),
        );
        ui.add_space(8.0);
        ui.heading(egui::RichText::new("Твоя игра. Твои правила.").size(34.0).strong());
        ui.label(
            egui::RichText::new("Minecraft Launcher нового поколения")
                .size(15.0)
                .color(egui::Color32::GRAY),
        );
        ui.add_space(28.0);

        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(17, 17, 20))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(43, 43, 48)))
            .corner_radius(egui::CornerRadius::same(20))
            .inner_margin(egui::Margin::same(24))
            .show(ui, |ui| {
                ui.set_min_height(230.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(28.0);
                    ui.label(egui::RichText::new("N").size(72.0).strong().color(egui::Color32::WHITE));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("МИР MINECRAFT ЖДЁТ").size(12.0).strong());
                    ui.label(
                        egui::RichText::new("Подключи аккаунт и выбери версию игры")
                            .size(13.0)
                            .color(egui::Color32::GRAY),
                    );
                    ui.add_space(18.0);
                    let _ = ui.add_enabled(false, egui::Button::new(
                        egui::RichText::new("▶   ИГРАТЬ").size(14.0).strong()
                    ).min_size(egui::vec2(190.0, 46.0)));
                    ui.label(
                        egui::RichText::new("Запуск станет доступен после настройки аккаунта и версии")
                            .size(10.0)
                            .color(egui::Color32::DARK_GRAY),
                    );
                });
            });

        ui.add_space(22.0);
        ui.horizontal(|ui| {
            info_card(ui, "АККАУНТ", "Не подключён");
            info_card(ui, "ВЕРСИЯ", "Не выбрана");
            info_card(ui, "СОСТОЯНИЕ", "Готов к настройке");
        });
    }
}

fn nav_item(ui: &mut egui::Ui, icon: &str, title: &str, page: Page, selected: &mut Page) {
    let active = *selected == page;
    let fill = if active {
        egui::Color32::from_rgb(35, 35, 40)
    } else {
        egui::Color32::TRANSPARENT
    };
    let text_color = if active {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(155, 155, 163)
    };

    let response = egui::Frame::new()
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icon).size(17.0).color(text_color));
                ui.label(egui::RichText::new(title).size(13.0).color(text_color).strong());
            });
        })
        .response
        .interact(egui::Sense::click());

    if response.clicked() {
        *selected = page;
    }
    ui.add_space(4.0);
}

fn placeholder_page(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.heading(egui::RichText::new(title).size(30.0).strong());
    ui.add_space(8.0);
    ui.label(egui::RichText::new(description).size(14.0).color(egui::Color32::GRAY));
    ui.add_space(24.0);
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(17, 17, 20))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(43, 43, 48)))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::same(22))
        .show(ui, |ui| {
            ui.label(egui::RichText::new("СКОРО").size(11.0).strong().color(egui::Color32::GRAY));
            ui.add_space(8.0);
            ui.label("Этот раздел будет реализован на следующих этапах разработки.");
        });
}

fn info_card(ui: &mut egui::Ui, label: &str, value: &str) {
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(17, 17, 20))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(43, 43, 48)))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(150.0);
            ui.label(egui::RichText::new(label).size(9.0).strong().color(egui::Color32::GRAY));
            ui.add_space(5.0);
            ui.label(egui::RichText::new(value).size(13.0).strong());
        });
}
