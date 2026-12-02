/**
 * The boxes of the application
 */

use gtk4::*;

use crate::*;

/**
 * Create the generix box.
 */
fn __box(orientation: Orientation, spacing: i32, margin: i32) -> Box
{
	let _box = Box::builder()
		.orientation(orientation)
		.spacing(spacing)
		.margin_start(margin)
		.margin_top(margin)
		.margin_end(margin)
		.margin_bottom(margin)
		.halign(Align::Center)
		.build();

	_box
}

/**
 * Create the all required boxes.
 */
pub fn main_boxes() -> (Box, Box, Box)
{
	let label_box = __box(Orientation::Vertical, LABEL_SPACING, LABEL_MARGIN);
	let button_box = __box(Orientation::Horizontal, BUTTON_SPACING, BUTTON_MARGIN);
	let main_box = __box(Orientation::Vertical, MAIN_SPACING, MAIN_MARGIN);

	(label_box, button_box, main_box)
}
