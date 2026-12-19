use eframe::{App, CreationContext, egui::{self, Pos2}};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::sync::OnceLock;

pub fn open(ctx: Arc<OnceLock<egui::Context>>, window: Window ) -> eframe::Result{
    env_logger::init(); // env_loggerを使うとRUST_LOG=debugでstderrにログが出る
    let options = eframe::NativeOptions{
        // [TODO]: 表示位置を調整
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "募集ページ",
        options,
        Box::new(|cc|{
            // let window = Window{
            //     show_notification: false,
            //     pass_number: 101010,
            //     notification_pos: Pos2 { x: 500.0, y: 500.0 },
            // };
            let _ = ctx.set(cc.egui_ctx.clone());
            Ok(Box::<Window>::new(window))
        }),
    )
}

pub enum AppCommand{
    PopUpNotification(String),
}

// #[derive(Default)]
pub struct Window{
    pub show_notification: bool,  // 通知を表示しているか
    pub pass_number: i32,         // 部屋番号
    pub notification_pos: Pos2,   // 通知のウィンドウの座標
    pub rx: Receiver<AppCommand>, // 外部からのリクエスト
}

impl eframe::App for Window{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame){
        egui::CentralPanel::default().show(ui, |ui|{
            ui.heading(format!("部屋番号: {}", self.pass_number));
            ui.checkbox(
                &mut self.show_notification,
                "Show Notification",
            );
        });

        if self.show_notification{
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("notification"),
                egui::ViewportBuilder::default()
                    .with_title("通知 - libe")
                    .with_position(self.notification_pos)
                    .with_inner_size([200.0, 100.0]),
                    |ui, _class| {
                    egui::CentralPanel::default().show(ui, |ui|{
                        ui.label("通知");
                        if ui.input(|i| i.viewport().close_requested()){
                            self.show_notification = false;
                        }
                        if let Some(val) = ui.input(|i| i.viewport().outer_rect.map(|r| r.min)) {
                            self.notification_pos = val;
                        }
                    });
                },
            );
        }

        while let Ok(cmd) = self.rx.try_recv(){
            match cmd{
                AppCommand::PopUpNotification(msg) => self.popup(msg.as_str()),
            }
        }
    }
}

impl Window{
    fn popup(&mut self, _text: &str){
        self.show_notification = true;
    }
}

pub fn popup_notification(_text: &str){
}
