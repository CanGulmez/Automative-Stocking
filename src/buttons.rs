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
	let button = Button::builder().label(label)
		.height_request(BUTTON_HEIGHT).width_request(BUTTON_WIDTH);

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
	(__button("Add/Update Item", Some("suggested-action")), 
	 __button("Delete Item", Some("destructive-action")),
	 __button("Query Item", None),
	 __button("Show Items", None))
}

/**
 * Create the 'Add Item' entry button.
 */
pub fn add_item_entry_button() -> Button
{
	__button("Add/Update Item", Some("suggested-action"))
}

/**
 * Create the 'Delete Item' entry button.
 */
pub fn delete_item_entry_button() -> Button
{
	__button("Delete Item", Some("suggested-action"))
}

/**
 * Create the 'Query Item' entry button.
 */
pub fn query_item_entry_button() -> Button
{
	__button("Query Item", Some("suggested-action"))
}
