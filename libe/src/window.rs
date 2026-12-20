use eframe::egui::WidgetText::RichText;
use eframe::egui::{self, Pos2};
use std::default;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::mpsc::Receiver;

pub fn open(ctx: Arc<OnceLock<egui::Context>>, window: Window) -> eframe::Result {
    env_logger::init(); // env_loggerを使うとRUST_LOG=debugでstderrにログが出る
    let options = eframe::NativeOptions {
        // [TODO]: 表示位置を調整
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([450.0, 300.0])
            .with_position([0.0, 0.0])
            .with_always_on_top(),
        //.with_resizable(false),
        // .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "募集ページ",
        options,
        Box::new(|cc| {
            // let window = Window{
            //     show_notification: false,
            //     pass_number: 101010,
            //     notification_pos: Pos2 { x: 500.0, y: 500.0 },
            // };
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let _ = ctx.set(cc.egui_ctx.clone());
            Ok(Box::<Window>::new(window))
        }),
    )
}

pub enum AppCommand {
    PopUpNotification(String),
}

// #[derive(Default)]
pub struct Window {
    pub pass_number: String,      // 部屋番号
    pub notification_pos: Pos2,   // 通知のウィンドウの座標
    pub rx: Receiver<AppCommand>, // 外部からのリクエスト
    pub msg: String,              //
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ui.all_styles_mut(|style|{
        //     style.text_styles.insert(
        //         egui::TextStyle::Heading,
        //         egui::FontId { size: 100.0, family: egui::FontFamily::Proportional },
        //     );
        // });
        // ui.set_pixels_per_point(10.0);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading(
                    egui::RichText::new(format!("部屋番号 {}", self.pass_number)).size(75.0),
                );
                ui.hyperlink_to(egui::RichText::new(format!("https://libe.prolab.club/?code={}", self.pass_number)).size(20.0), format!("https://libe.prolab.club/?code={}", self.pass_number));
                // egui::RichText::new(format!("https://libe.prolab.club/?code={}", self.pass_number)).size(20.0)
                // ui.image(egui::include_image!(
                //     "../assets/images/qrcode.png"
                // ));
            });
        });

        // viewport の生成
        ui.ctx().show_viewport_immediate(
            egui::ViewportId::from_hash_of("notification"),
            egui::ViewportBuilder::default()
                .with_title("通知 - libe")
                .with_position(self.notification_pos)
                .with_inner_size([280.0, 500.0])
                .with_always_on_top(),
            //.with_decorations(false),
            //.with_resizable(false),
            |ui, _class| {
                // let area = ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::drag());
                // if area.drag_started_by(egui::PointerButton::Primary) {
                //     ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                // }
                egui::Panel::top("notification").show(ui, |ui| {
                    // aui.all_styles_mut(|style|{
                    //     style.text_styles.insert(
                    //         egui::TextStyle::Heading,
                    //         egui::FontId::default(),
                    //     );
                    // });
                    ui.set_pixels_per_point(1.25);
                    ui.heading("通知");
                });
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.label(&self.msg);
                        });
                    // ui.label("通知");

                    if ui.input(|i| i.viewport().close_requested()) {
                        // ここが呼ばれることある？
                    }
                    // let area = ui.interact(
                    //     ui.max_rect(),
                    //     ui.scope_id().with("drag"),
                    //     egui::Sense::click_and_drag(),
                    // );
                    // if area.drag_started_by(egui::PointerButton::Primary) {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    // }
                });
            },
        );

        while let Ok(cmd) = self.rx.try_recv() {
            match cmd {
                AppCommand::PopUpNotification(msg) => self.popup(msg),
            }
        }
    }
}

impl Window {
    fn popup(&mut self, msg: String) {
        // self.show_notification = true;
        self.msg = msg + "\n" + self.msg.as_str();
    }
}

// pub fn popup_notification(_text: &str){
// }
