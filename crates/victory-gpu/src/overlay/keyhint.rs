//! The KeyHint panel: the keys of what the player is doing right now, at
//! the bottom of the picture — on foot, at the wheel, on a bike, in a boat,
//! or in the air. Which one it is comes from the title's own state
//! (`victory_hle::keyhint`, through [`feed`]); F4 shows and hides it, and
//! `overlay.txt` remembers that across restarts (`crate::overlay`).
//!
//! A row lights when the stand-in pad carries what its key sends
//! (`victory_hle::modules::gameinput` publishes the buttons and the sticks
//! it hands the title), so what is lit is what the title is being told, not
//! a table of ours that could drift. The mouse's buttons are the triggers:
//! whether the look is armed is not published, so those rows stay quiet.
//!
//! Drawn in the Tactical Slate family the F3 HUD and the F1 menu use: a dark
//! glass strip, one hairline, keycaps and short actions, no interaction.

use egui::{Align, Align2, Color32, FontData, FontDefinitions, FontFamily, Layout, Margin, RichText, Stroke, vec2};

use super::feed::{Controls, Pad};

/// egui's own fonts have no Cyrillic: the panel's Russian comes from the
/// system's typefaces, read once on the first draw (nothing of them is
/// carried in the binary, and a system without them keeps egui's own).
fn install_fonts(ctx: &egui::Context) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut fonts = FontDefinitions::default();
        if let Some(bytes) = system_font("segoeui.ttf") {
            fonts.font_data.insert("segui".to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
            if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
                proportional.insert(0, "segui".to_owned());
            }
        }
        if let Some(bytes) = system_font("consola.ttf") {
            fonts.font_data.insert("consolas".to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
            if let Some(monospace) = fonts.families.get_mut(&FontFamily::Monospace) {
                monospace.push("consolas".to_owned());
            }
        }
        ctx.set_fonts(fonts);
    });
}

/// A typeface of this Windows, if it is there.
fn system_font(file: &str) -> Option<Vec<u8>> {
    let directory = std::env::var_os("WINDIR")?;
    let path = std::path::Path::new(&directory).join("Fonts").join(file);
    std::fs::read(&path).ok()
}

const TEXT: Color32 = Color32::from_rgb(238, 241, 246);
const SUBTEXT: Color32 = Color32::from_rgb(196, 203, 216);
const DIM: Color32 = Color32::from_rgb(138, 147, 166);
const AMBER: Color32 = Color32::from_rgb(240, 178, 58);
const BORDER: Color32 = Color32::from_rgb(38, 44, 56);
const KEY_BORDER: Color32 = Color32::from_rgb(56, 64, 82);
const KEY_FILL: Color32 = Color32::from_rgb(30, 34, 44);
const LIT_FILL: Color32 = Color32::from_rgb(240, 178, 58);
const LIT_TEXT: Color32 = Color32::from_rgb(11, 12, 15);

// The stand-in pad's buttons, as `gameinput` sends them.
const VIEW: u32 = 0x2;
const A: u32 = 0x4;
const B: u32 = 0x8;
const X: u32 = 0x10;
const Y: u32 = 0x20;
const RIGHT: u32 = 0x200;
const LB: u32 = 0x400;
const RB: u32 = 0x800;
const L3: u32 = 0x1000;
const R3: u32 = 0x2000;

/// What a row lights on.
#[derive(Clone, Copy)]
enum Lit {
    Button(u32),
    LeftStick,
    RightStick,
    /// The mouse's buttons are the triggers in our build; the arm (the look
    /// after F2) is not published, so these rows stay unlit.
    Trigger,
}

/// One hint: the key, the button the title draws, what it does, what lights
/// it.
struct Hint {
    key: &'static str,
    pad: &'static str,
    action: &'static str,
    lit: Lit,
}

const fn hint(key: &'static str, pad: &'static str, action: &'static str, lit: Lit) -> Hint {
    Hint { key, pad, action, lit }
}

/// On foot: the scheme is the title's default one — A (Shift) jumps, X
/// (Space) is the punch, L3 (Ctrl) is the sprint, and the reload sits on X
/// too; the D-pad's right (E) starts the Focus slowdown.
fn foot() -> Vec<Hint> {
    vec![
        hint("WASD", "стик", "Движение", Lit::LeftStick),
        hint("Мышь", "стик", "Камера · F2", Lit::RightStick),
        hint("Shift", "A", "Прыжок", Lit::Button(A)),
        hint("Space", "X", "Удар", Lit::Button(X)),
        hint("Ctrl", "L3", "Ускорение", Lit::Button(L3)),
        hint("Q", "RB", "Укрытие", Lit::Button(RB)),
        hint("ЛКМ", "RT", "Огонь", Lit::Trigger),
        hint("ПКМ", "LT", "Прицел", Lit::Trigger),
        hint("X", "X", "Перезарядка", Lit::Button(X)),
        hint("Tab", "LB", "Оружие", Lit::Button(LB)),
        hint("F", "Y", "Транспорт", Lit::Button(Y)),
        hint("V", "VIEW", "Карта", Lit::Button(VIEW)),
        hint("E / →", "D→", "Фокус · замедление", Lit::Button(RIGHT)),
    ]
}

/// At the wheel: the mouse's buttons are the title's triggers (RT gas, LT
/// brake); A/D steer the left stick; the handbrake moved to A, the drive-by
/// shot is RB, Ctrl is L3, V opens the map.
fn car() -> Vec<Hint> {
    vec![
        hint("ЛКМ", "RT", "Газ", Lit::Trigger),
        hint("ПКМ", "LT", "Назад", Lit::Trigger),
        hint("A / D", "стик", "Руль", Lit::LeftStick),
        hint("Shift", "A", "Ручник", Lit::Button(A)),
        hint("Q", "RB", "Стрельба", Lit::Button(RB)),
        hint("Ctrl", "L3", "Гудок", Lit::Button(L3)),
        hint("F", "Y", "Выйти", Lit::Button(Y)),
        hint("V", "VIEW", "Карта", Lit::Button(VIEW)),
        hint("C", "R3", "Обзор назад", Lit::Button(R3)),
        hint("Tab", "LB", "Оружие", Lit::Button(LB)),
        hint("E / →", "D→", "Фокус · замедление", Lit::Button(RIGHT)),
        hint("Мышь", "стик", "Камера · F2", Lit::RightStick),
    ]
}

/// On a motorcycle or a bicycle: the same wheel, `Сойти` on Y.
fn bike() -> Vec<Hint> {
    vec![
        hint("ЛКМ", "RT", "Газ", Lit::Trigger),
        hint("ПКМ", "LT", "Тормоз", Lit::Trigger),
        hint("A / D", "стик", "Руль", Lit::LeftStick),
        hint("Shift", "A", "Ручник", Lit::Button(A)),
        hint("Q", "RB", "Стрельба", Lit::Button(RB)),
        hint("Ctrl", "L3", "Гудок", Lit::Button(L3)),
        hint("F", "Y", "Сойти", Lit::Button(Y)),
        hint("V", "VIEW", "Карта", Lit::Button(VIEW)),
        hint("C", "R3", "Обзор назад", Lit::Button(R3)),
        hint("Tab", "LB", "Оружие", Lit::Button(LB)),
        hint("E / →", "D→", "Фокус · замедление", Lit::Button(RIGHT)),
    ]
}

/// In a boat: no handbrake, the same triggers.
fn boat() -> Vec<Hint> {
    vec![
        hint("ЛКМ", "RT", "Тяга", Lit::Trigger),
        hint("ПКМ", "LT", "Задний ход", Lit::Trigger),
        hint("A / D", "стик", "Руль", Lit::LeftStick),
        hint("Ctrl", "L3", "Гудок", Lit::Button(L3)),
        hint("F", "Y", "Выйти", Lit::Button(Y)),
        hint("V", "VIEW", "Карта", Lit::Button(VIEW)),
        hint("C", "R3", "Обзор назад", Lit::Button(R3)),
        hint("E / →", "D→", "Фокус · замедление", Lit::Button(RIGHT)),
        hint("Мышь", "стик", "Камера · F2", Lit::RightStick),
        hint("Tab", "LB", "Оружие", Lit::Button(LB)),
    ]
}

/// In the air: the triggers are thrust and brakes, the rudder is on the
/// bumpers (`Q` is RB, `Tab` is LB), the gear on L3.
fn air() -> Vec<Hint> {
    vec![
        hint("ЛКМ", "RT", "Тяга", Lit::Trigger),
        hint("ПКМ", "LT", "Торможение", Lit::Trigger),
        hint("WASD", "стик", "Тангаж / крен", Lit::LeftStick),
        hint("Q", "RB", "Руление", Lit::Button(RB)),
        hint("Tab", "LB", "Руление", Lit::Button(LB)),
        hint("Ctrl", "L3", "Шасси", Lit::Button(L3)),
        hint("F", "Y", "Выйти", Lit::Button(Y)),
        hint("V", "VIEW", "Карта", Lit::Button(VIEW)),
        hint("C", "R3", "Обзор назад", Lit::Button(R3)),
        hint("Мышь", "стик", "Камера · F2", Lit::RightStick),
    ]
}

/// The panel's title and hints for `controls`.
fn table(controls: Controls) -> (&'static str, Vec<Hint>) {
    match controls {
        Controls::Foot => ("Пешком", foot()),
        Controls::Car => ("Машина", car()),
        Controls::Bike => ("Мото", bike()),
        Controls::Boat => ("Лодка", boat()),
        Controls::Air => ("Авиа", air()),
    }
}

/// Whether `lit` is on at this reading.
fn lit(lit: Lit, pad: Option<Pad>) -> bool {
    let Some(pad) = pad else { return false };
    match lit {
        Lit::Button(bit) => pad.buttons & bit != 0,
        Lit::LeftStick => pad.left_x.abs() > 0.35 || pad.left_y.abs() > 0.35,
        Lit::RightStick => pad.right_x.abs() > 0.35 || pad.right_y.abs() > 0.35,
        Lit::Trigger => false,
    }
}

/// Paints the panel at the bottom centre of the picture.
pub(crate) fn draw(ctx: &egui::Context, controls: Controls, pad: Option<Pad>) {
    install_fonts(ctx);
    let (title, hints) = table(controls);
    let opacity = (0.75 * crate::live::HUD_OPACITY.get()).clamp(0.4, 0.95);
    egui::Area::new(egui::Id::new("victory keyhint"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0))
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            let shown = egui::Frame::new()
                .fill(rgba_f(11, 12, 15, opacity))
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(4.0)
                .inner_margin(Margin { left: 10, right: 10, top: 6, bottom: 6 })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("KEYHINT").size(8.5).monospace().strong().color(AMBER));
                        ui.add_space(7.0);
                        ui.label(RichText::new(title).size(12.5).strong().color(TEXT));
                        ui.add_space(9.0);
                        ui.label(RichText::new("F4 · скрыть").size(8.5).monospace().color(DIM));
                    });
                    ui.add_space(4.0);
                    let half = hints.len().div_ceil(2);
                    ui.horizontal_top(|ui| {
                        column(ui, &hints[..half], pad);
                        ui.add_space(16.0);
                        column(ui, &hints[half..], pad);
                    });
                })
                .response;
            // One amber hairline along the top edge, like the HUD's ticks.
            let line = egui::Rect::from_min_size(shown.rect.min, vec2(shown.rect.width(), 1.5));
            ui.painter().rect_filled(line, 0.0, AMBER);
        });
}

/// One column of hints; what is pressed now is lit.
fn column(ui: &mut egui::Ui, hints: &[Hint], pad: Option<Pad>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for item in hints {
            let on = lit(item.lit, pad);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.allocate_ui_with_layout(vec2(54.0, 17.0), Layout::left_to_right(Align::Center), |ui| {
                    keycap(ui, item.key, on);
                });
                ui.allocate_ui_with_layout(vec2(34.0, 17.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.label(RichText::new(item.pad).size(8.0).monospace().color(if on { AMBER } else { DIM }));
                });
                ui.label(RichText::new(item.action).size(10.5).color(if on { TEXT } else { SUBTEXT }));
            });
        }
    });
}

/// One keycap, amber while its key is held.
fn keycap(ui: &mut egui::Ui, key: &str, on: bool) {
    egui::Frame::new()
        .fill(if on { LIT_FILL } else { KEY_FILL })
        .stroke(Stroke::new(1.0_f32, if on { LIT_FILL } else { KEY_BORDER }))
        .corner_radius(2.0)
        .inner_margin(Margin { left: 5, right: 5, top: 2, bottom: 2 })
        .show(ui, |ui| {
            ui.label(RichText::new(key).size(9.5).monospace().strong().color(if on { LIT_TEXT } else { TEXT }));
        });
}

/// An unmultiplied colour with `alpha` (against the picture, not our own).
fn rgba_f(r: u8, g: u8, b: u8, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u16;
    Color32::from_rgba_premultiplied(
        ((r as u16 * a + 127) / 255) as u8,
        ((g as u16 * a + 127) / 255) as u8,
        ((b as u16 * a + 127) / 255) as u8,
        a as u8,
    )
}
