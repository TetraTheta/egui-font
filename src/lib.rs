use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};

pub fn set_font(ctx: &Context) {
  static FONT_BYTES: &[u8] = include_bytes!("../assets/sarasa-ui-k-regular-subset.otf");

  let mut fonts = FontDefinitions::empty();

  fonts.font_data.insert("sarasa-ui-k".to_owned(), Arc::new(FontData::from_static(FONT_BYTES)));

  fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "sarasa-ui-k".to_owned());
  fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "sarasa-ui-k".to_owned());

  ctx.set_fonts(fonts);
}
