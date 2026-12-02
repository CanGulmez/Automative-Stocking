/**
 * The buttons of the application
 */

use gtk4::*;

use crate::*;

/**
 * Create the generic button.
 */
fn __button(label: &str, action: Option<&str>) -> Button
{
	let button = Button::builder()
		.label(label)
		.height_request(BUTTON_HEIGHT)
		.width_request(BUTTON_WIDTH);

	match action
	{
		Some(act) => button.css_classes(["circular", act]).build(),
		None => button.css_classes(["circular"]).build()
	}
}

/**
 * Create the all required buttons.
 */
pub fn main_buttons() -> (Button, Button, Button, Button)
{
	let add_item = __button("Add Item", Some("suggested-action"));
	let remove_item = __button("Remove Item", Some("destructive-action"));
	let query_item = __button("Query Item", None);
	let show_items = __button("Show Items", None);

	(add_item, remove_item, query_item, show_items)
}
