use gpui::Rgba;

fn brightness(r: u8, g: u8, b: u8) -> f32 {
    (r as f32 * 299.0 + g as f32 * 587.0 + b as f32 * 114.0) / 1000.0
}

pub fn contrast(color: Rgba) -> Rgba {
    if brightness(
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
    ) < 140.0
    {
        crate::shared::ui::views::design::theme::rgb(0xffffff)
    } else {
        crate::shared::ui::views::design::theme::rgb(0x000000)
    }
}
