use eframe::egui::{self, Pos2};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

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
    pub pass_number: i32,           // 部屋番号
    pub notification_pos: Pos2,     // 通知のウィンドウの座標
    pub rx: Receiver<AppCommand>,   // 外部からのリクエスト
    pub close_at: Option<Instant>,  // 通知の閉じる時間
    pub msg: String,                // 
}

impl eframe::App for Window{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame){
        let show: bool = matches!(self.close_at, Some(val) if val >= Instant::now()); // 表示するか
        
        egui::CentralPanel::default().show(ui, |ui|{
            ui.heading(format!("部屋番号: {}", self.pass_number));
            // ui.checkbox(
            //     &mut self.show_notification,
            //     "Show Notification",
            // );
            if let Some(_val) = self.close_at {
                ui.label(format!("time is waiting, {}", show));
            }
            ui.request_repaint();
        });

        // if show {

        // let central_panel: FnMut = if show {
            
        // } else {
        //     egui::CentralPanel::default().frame(egui::Frame::NONE.fill(egui::Color32::TRANSPARENT)).show(ui, |ui|{})
        // };
        
        {
            // viewport の生成
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("notification"),
                egui::ViewportBuilder::default()
                    .with_title("通知 - libe")
                    .with_position(self.notification_pos)
                    .with_inner_size([200.0, 100.0])
                    .with_always_on_top()
                    .with_transparent(true),
                |ui, _class| {
                    // egui::Panel::top("my_panel").show(ui, |ui|{
                    //     ui.label("Hello, top!");
                    // });
                    ui.send_viewport_cmd(egui::ViewportCommand::Visible(show));
                    egui::CentralPanel::default()
                        .show(ui, |ui|{
                            ui.label("通知");
                            ui.label(format!("text: {}", self.msg));
                            if ui.input(|i| i.viewport().close_requested()){
                                self.close_at = None;
                            }
                            if let Some(val) = ui.input(|i| i.viewport().outer_rect.map(|r| r.min)) {
                                self.notification_pos = val;
                            }
                        }
                    )
                },
            );
        }
        // else{
        //      self.show_notification = false;
        // }

        while let Ok(cmd) = self.rx.try_recv(){
            match cmd{
                AppCommand::PopUpNotification(msg) => self.popup(msg),
            }
            self.close_at = Some(Instant::now() + Duration::from_secs(5));
            ui.request_repaint();
        }
        if let Some(time) = self.close_at{
            ui.request_repaint_after(time - Instant::now());
        }
    }
}

impl Window{
    fn popup(&mut self, msg: String){
        // self.show_notification = true;
        self.msg = msg;
    }
}

// pub fn popup_notification(_text: &str){
// }
