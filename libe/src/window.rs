use eframe::egui::{self, Pos2};

pub fn open() -> eframe::Result{
    env_logger::init(); // env_loggerを使うとRUST_LOG=debugでstderrにログが出る
    let options = eframe::NativeOptions{
        // [TODO]: 表示位置を調整
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "募集ページ",
        options,
        Box::new(|_cc|{
            let window = Window{
                show_notification: false,
                pass_number: 101010,
                notification_pos: Pos2 { x: 500.0, y: 500.0 },
            };
            Ok(Box::<Window>::new(window))
        }),
    )
}

#[derive(Default)]
struct Window{
    show_notification: bool,  // 通知を表示しているか
    pass_number: i32,         // 部屋番号
    notification_pos: Pos2    // 通知のウィンドウの座標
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
    }
}
