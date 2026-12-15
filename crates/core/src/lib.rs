#![forbid(unsafe_code)]

pub mod error;
pub mod geometry;
pub mod model;
pub mod mutate;
pub mod rev;
pub mod space;
pub mod style;
pub mod theme;
pub mod validate;
pub mod vars;

pub use error::{MutationError, ValidationError};
pub use geometry::{edge_ends, side_anchor, side_facing, sides_inset, sides_polygon};
pub use model::{
    CIRCLE_SIDES, Canvas, Edge, End, MIN_SIDES, Node, NodeKind, Side, is_font, is_image,
    object_mut, sides_of, space_path, url_path,
};
pub use mutate::{PRESET_SLOTS, is_canvas_color};
pub use rev::{fresh_id, rev};
pub use space::{child_of, inner_id, is_space_id, nth_name, reparented, untitled};
pub use style::{
    DASHES, LEFT_ALIGN, MID_STROKE, SOLID, STROKES, align, dash, stroke_scale, stroke_width,
};
pub use theme::{
    ACCENT, ACCENT_B, BACKGROUND, DEFAULT_FONT, FONT_ROLES, Fonts, MAX_COLORS, MIN_COLORS, PRESETS,
    PRIMARY, PRIMARY_TEXT, ROLES, SECONDARY, SECONDARY_TEXT, Style, TEXT, Theme, default_styles,
};
pub use validate::validate;
pub use vars::{Vars, interpolate, plain_file};
