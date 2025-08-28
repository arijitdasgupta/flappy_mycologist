use embedded_graphics::{
    mono_font::{ascii::FONT_8X13, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::Point,
    text::Text,
    Drawable,
};

use crate::{Draw, Tick};

const TEXT_Y: i32 = 25;
const MAX_OFFSET: i32 = -1000;

pub struct Message<'a> {
    text_horizontal_position: i32,
    font: MonoTextStyle<'a, BinaryColor>,
}

impl Message<'_> {
    pub fn new() -> Self {
        Self {
            text_horizontal_position: 130,
            font: MonoTextStyle::new(&FONT_8X13, BinaryColor::On),
        }
    }
}

impl Draw for Message<'_> {
    fn draw_on_display(&self, display: &mut crate::DisplayType) {
        if self.text_horizontal_position > MAX_OFFSET {
            let _ = Text::new(
                "HAPPY BIRTHDAAY JULIA!!! I HOPE YOU ENJOY COLLECTING THESE MUSHROOMS - ARIJIT",
                Point::new(self.text_horizontal_position, TEXT_Y),
                self.font,
            )
            .draw(display);
        }
    }
}

impl Tick for Message<'_> {
    fn tick(
        &mut self,
        _frame_count: u32,
        _random_byte: u8,
        _random_bool: bool,
        _booped: bool,
    ) -> bool {
        if self.text_horizontal_position > MAX_OFFSET {
            self.text_horizontal_position -= 2;
        }

        return true;
    }
}
