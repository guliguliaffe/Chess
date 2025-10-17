use eframe::glow::GREEN;
use egui::{Button, Color32, IconData, Response, epaint::color, include_image, vec2};

fn main() {
    let img = include_bytes!("icon.png");
    let icon_data = eframe::icon_data::from_png_bytes(img).unwrap();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 1000.0])
            .with_icon(icon_data),
        ..Default::default()
    };
    let rows = 8usize;
    let cols = 8usize;
    let board = [
        [
            Some(Figur::Turm),
            Some(Figur::Springer),
            Some(Figur::Läufer),
            Some(Figur::Dame),
            Some(Figur::König),
            Some(Figur::Läufer),
            Some(Figur::Springer),
            Some(Figur::Turm),
        ],
        [
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
        ],
        [None, None, None, None, None, None, None, None],
        [None, None, None, None, None, None, None, None],
        [None, None, None, None, None, None, None, None],
        [None, None, None, None, None, None, None, None],
        [
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
            Some(Figur::Bauer),
        ],
        [
            Some(Figur::Turm),
            Some(Figur::Springer),
            Some(Figur::Läufer),
            Some(Figur::Dame),
            Some(Figur::König),
            Some(Figur::Läufer),
            Some(Figur::Springer),
            Some(Figur::Turm),
        ],
    ];
    eframe::run_simple_native("Zhess", options, move |ctx, _frame| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Zhess").on_hover_text("Lhess");
            egui::Grid::new("chessboard")
                .striped(true)
                .min_col_width(40.)
                .max_col_width(40.)
                .min_row_height(0.)
                .spacing(vec2(1., 1.))
                .show(ui, |ui| {
                    Test(ui, &board);
                });
        });
    })
    .unwrap();
}
#[derive(Debug)]
enum Figur {
    Bauer,
    Springer,
    König,
    Dame,
    Turm,
    Läufer,
}

fn Test(ui: &mut egui::Ui, board: &[[Option<Figur>; 8]; 8]) {
    let mut color;
    for row in 0..8 {
        println!();
        for col in 0..8 {
            if (col + row) % 2 == 0 {
                color = (55, 55, 55);
            } else {
                color = (22, 22, 22);
            }
            //match  {}
            let mut response = match &board[row][col] {
                Some(x) => ui.add(
                    egui::Button::new(format!("{x:?}"))
                        .fill(Color32::from_rgb(color.0, color.1, color.2))
                        .min_size(vec2(40., 40.)),
                ),
                None => ui.add(
                    egui::Button::new(format!(""))
                        .fill(Color32::from_rgb(color.0, color.1, color.2))
                        .min_size(vec2(40., 40.)),
                ),
            };
        }
        ui.end_row();
    }
}
