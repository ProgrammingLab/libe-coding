// use eframe::egui;

// pub fn open() -> eframe::Result{
//     let options = eframe::NativeOptions{
//         viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
//         ..Default::default()
//     };
//     eframe::run_native(
//         "通知",
//         options,
//         Box::new(|cc|{
//             egui_extras::install_image_loaders(&cc.egui_ctx);

//             Ok(Box::<Window>::default())
//         })
//     )
// }

// struct Window{
//     name: String,
//     age: u32
// }

// impl Default for Window{
//     fn default() -> Self{
//         Self{
//             name: "Ferris".to_owned(),
//             age: 15
//         }
//     }
// }

// impl eframe::App for Window{
//     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame){
//         egui::CentralPanel::default().show(ui, |ui|{
//             ui.heading("title");
//             ui.horizontal(|ui|{
//                 let name_label = ui.label("Your name: ");
//                 ui.text_edit_singleline(&mut self.name)
//                     .labelled_by(name_label.id);
//             });
//             ui.add(egui::Slider::new(&mut self.age, 0..=120).text("age"));
//             if ui.button("Increment").clicked(){
//                 self.age += 1;
//             }
//             ui.label(format!("Hello '{}', age {}", self.name, self.age));
//         });
//     }
// }