use eframe::egui::{self, Pos2};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn open(ctx: Arc<OnceLock<egui::Context>>, window: Window ) -> eframe::Result{
    env_logger::init(); // env_loggerを使うとRUST_LOG=debugでstderrにログが出る
    let options = eframe::NativeOptions{
        // [TODO]: 表示位置を調整
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([320.0, 240.0]),
            //.with_resizable(false),
            // .with_decorations(false),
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
    pub pass_number: i32,           // 部屋番号
    pub notification_pos: Pos2,     // 通知のウィンドウの座標
    pub rx: Receiver<AppCommand>,   // 外部からのリクエスト
    pub msg: String,                // 
}

impl eframe::App for Window{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame){
        
        egui::CentralPanel::default()
            .show(ui, |ui|{
                ui.heading(format!("部屋番号: {}", self.pass_number));
                let area = ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::drag());
                // if area.drag_started_by(egui::PointerButton::Primary) {
                //     ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                // }
            }
        );

        // viewport の生成
        ui.ctx().show_viewport_immediate(
            egui::ViewportId::from_hash_of("notification"),
            egui::ViewportBuilder::default()
                .with_title("通知 - libe")
                .with_position(self.notification_pos)
                .with_inner_size([200.0, 100.0]),
                //.with_always_on_top()
                //.with_decorations(false),
                //.with_resizable(false),
            |ui, _class| {
                // let area = ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::drag());
                // if area.drag_started_by(egui::PointerButton::Primary) {
                //     ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                // }
                egui::Panel::top("notification").show(ui, |ui|{
                    ui.label("通知");
                    // let area = ui.interact(
                    //     ui.max_rect(),
                    //     ui.scope_id().with("drag"),
                    //     egui::Sense::click_and_drag(),
                    // );
                    // if area.drag_started_by(egui::PointerButton::Primary) {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    // }
                });
                egui::CentralPanel::default()
                    .show(ui, |ui|{
                        // ui.label("通知");
                        ui.label(&self.msg);
                        if ui.input(|i| i.viewport().close_requested()){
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
                    }
                );
            },
        );

        while let Ok(cmd) = self.rx.try_recv(){
            match cmd{
                AppCommand::PopUpNotification(msg) => self.popup(msg),
            }
        }
    }
}

impl Window{
    fn popup(&mut self, msg: String){
        // self.show_notification = true;
        self.msg += (msg + "\n").as_str();
    }
}

// pub fn popup_notification(_text: &str){
// }
