/**
 * The boxes of the application
 */

use gtk4::*;
use crate::*;

/**
 * Create the generix box.
 */
fn __box(orientation: Orientation, spacing: i32, margin: i32, halign: Align) -> Box
{
	Box::builder().orientation(orientation).spacing(spacing)
		.margin_start(margin).margin_top(margin).margin_end(margin)
		.margin_bottom(margin).halign(halign).hexpand(true).vexpand(false).build()
}

/**
 * Create the all main boxes.
 */
pub fn main_boxes() -> (Box, Box, Box)
{
	(__box(Orientation::Vertical, LABEL_SPACING, LABEL_MARGIN, Align::Center),
	 __box(Orientation::Horizontal, BUTTON_SPACING, BUTTON_MARGIN, Align::Center),
	 __box(Orientation::Vertical, MAIN_SPACING, MAIN_MARGIN, Align::Center))
}

/**
 * Create the void box.
 */
pub fn void_box() -> Box
{
	Box::builder().hexpand(true).vexpand(true).height_request(VOID_BOX_MIN_HEIGHT).build()
}

/**
 * Create the 'Add Item' box.
 */
pub fn add_item_box() -> Box
{
	__box(Orientation::Vertical, SUBWINDOW_SPACING, SUBWINDOW_MARGIN, Align::Fill)
}

/**
 * Create the 'Delete Item' box.
 */
pub fn delete_item_box() -> Box
{
	__box(Orientation::Vertical, SUBWINDOW_SPACING, SUBWINDOW_MARGIN, Align::Fill)
}

/**
 * Create the 'Query Item' box.
 */
pub fn query_item_box() -> Box
{
	__box(Orientation::Vertical, SUBWINDOW_SPACING, SUBWINDOW_MARGIN, Align::Fill)
}

/**
 * Create the 'Show Item' box.
 */
pub fn show_items_box() -> Box
{
	__box(Orientation::Vertical, SUBWINDOW_SPACING, SUBWINDOW_MARGIN, Align::Fill)
}

/**
 * Create the barcode entry box.
 */
pub fn barcode_entry_box() -> Box
{
	__box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start)
}

/**
 * Create the entry boxes.
 */
pub fn entry_boxes() -> (Box, Box, Box, Box, Box, Box)
{
	(__box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start), 
	 __box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start),
	 __box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start),
	 __box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start),
	 __box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start),
	 __box(Orientation::Horizontal, ENTRY_BOX_SPACING, ENTRY_BOX_MARGIN, Align::Start))
}
