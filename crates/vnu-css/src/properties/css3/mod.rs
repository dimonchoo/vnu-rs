pub mod align;
pub mod anchor;
pub mod animation;
pub mod background;
pub mod border;
pub mod box_model;
pub mod color;
pub mod column;
pub mod contain;
pub mod content;
pub mod counterstyle;
pub mod display;
pub mod effects;
pub mod flex;
pub mod font;
pub mod fontface;
pub mod fontfeaturevalues;
pub mod fontpalettevalues;
pub mod fragmentation;
pub mod grid;
pub mod image;
pub mod inline;
pub mod list;
pub mod marquee;
pub mod outline;
pub mod overflow;
pub mod page;
pub mod position;
pub mod ruby;
pub mod scroll;
pub mod speech;
pub mod table;
pub mod text;
pub mod transform;
pub mod transition;
pub mod ui;
pub mod viewport;
pub mod writing;

// Every property module stays reachable at its flat path
// (`properties::css3::css_foo`) through these re-exports.
pub use align::*;
pub use anchor::*;
pub use animation::*;
pub use background::*;
pub use border::{
    block::*, css_border, css_border_color, css_border_style, css_border_width, image::*,
    inline::*, radius::*, side::*,
};
pub use box_model::{margin::*, padding::*, sizing::*};
pub use color::*;
pub use column::*;
pub use contain::*;
pub use content::*;
pub use display::*;
pub use effects::*;
pub use flex::*;
pub use font::{
    css_font, css_font_family, css_font_feature_settings, css_font_kerning,
    css_font_language_override, css_font_optical_sizing, css_font_palette, css_font_size,
    css_font_size_adjust, css_font_style, css_font_variation_settings, css_font_weight,
    css_font_width, synthesis::*, variant::*,
};
pub use fragmentation::*;
pub use grid::*;
pub use image::*;
pub use inline::*;
pub use list::*;
pub use marquee::*;
pub use outline::*;
pub use overflow::*;
pub use position::*;
pub use ruby::*;
pub use scroll::{
    css_overscroll_behavior, css_overscroll_behavior_block, css_overscroll_behavior_inline,
    css_overscroll_behavior_x, css_overscroll_behavior_y, css_scroll_behavior,
    css_scroll_snap_align, css_scroll_snap_stop, css_scroll_snap_type, css_scrollbar_color,
    css_scrollbar_gutter, css_scrollbar_width, margin::*, padding::*,
};
pub use speech::{
    aural::*, css_cue, css_cue_after, css_cue_before, css_pause, css_pause_after, css_pause_before,
    css_rest, css_rest_after, css_rest_before, css_speak, css_speak_as, voice::*,
};
pub use table::*;
pub use text::{
    css_text_align, css_text_align_all, css_text_align_last, css_text_group_align, css_text_indent,
    css_text_justify, css_text_shadow, css_text_size_adjust, css_text_transform, decoration::*,
    emphasis::*, spacing::*, wrap::*,
};
pub use transform::*;
pub use transition::*;
pub use ui::*;
pub use writing::*;
