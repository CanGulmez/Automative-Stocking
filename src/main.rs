/**
 * The main implementation of the application
 */

mod config;
mod labels;
mod buttons;
mod boxes;
mod callbacks;

use gtk4::*;
use gtk4::prelude::*;

use config::*;
use labels::*;
use buttons::*;
use boxes::*;
use callbacks::*;

fn main()
{
	/* Create the application entity. */
	let app = Application::builder()
		.application_id(APP_ID)
		.build();

	/* Connect the application to the main implementation. */
	app.connect_activate(main_window);

	/* Run the application. */
	app.run();
}

fn main_window(app: &Application)
{
	/* Create the all required widgets. */
	let (header_label, intro_label) = main_labels();
	let (label_box, button_box, main_box) = main_boxes();
	let (add_item_button, remove_item_button, 
		 query_item_button, show_items_button) = main_buttons();

	/* Connect the button into the associated callbacks. */
	add_item_button.connect_clicked(add_item_callback);
	remove_item_button.connect_clicked(remove_item_callback);
	query_item_button.connect_clicked(query_item_callback);
	show_items_button.connect_clicked(show_items_callback);
	
	/* Put the widgets into the dedicated boxes. */
	label_box.append(&header_label);
	label_box.append(&intro_label);
	button_box.append(&add_item_button);
	button_box.append(&remove_item_button);
	button_box.append(&query_item_button);
	button_box.append(&show_items_button);
	main_box.append(&label_box);
	main_box.append(&button_box);

	/* Create the main application window. */
	let main_window = ApplicationWindow::builder()
		.application(app)
		.title("Automative Stocking")
		.child(&main_box).build();

	/* Present the main window. */
	main_window.present();
}
 