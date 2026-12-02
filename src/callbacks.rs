/**
 * The callback of the application
 */

use gtk4::*;

use crate::*;

/**
 * Define the 'Add Item' button callback.
 */
pub fn add_item_callback(button: &Button)
{
	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Add Item to the Stock")
		.default_height(600)
		.default_width(800)
		.build();

	/* Present the window. */
	add_item_window.present();
}

/**
 * Define the 'Remove Item' button callback.
 */
pub fn remove_item_callback(button: &Button)
{
	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Remove Item from the Stock")
		.default_height(600)
		.default_width(800)
		.build();

	/* Present the window. */
	add_item_window.present();
}

/**
 * Define the 'Query Item' button callback.
 */
pub fn query_item_callback(button: &Button)
{
	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Query Item in the Stock")
		.default_height(600)
		.default_width(800)
		.build();

	/* Present the window. */
	add_item_window.present();
}

/**
 * Define the 'Show Items' button callback.
 */
pub fn show_items_callback(button: &Button)
{
	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Show Items of the Stock")
		.default_height(600)
		.default_width(800)
		.build();

	/* Present the window. */
	add_item_window.present();
}
