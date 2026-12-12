/**
 * The main implementation of the application
 */

mod config;
mod labels;
mod buttons;
mod boxes;
mod callbacks;
mod database;
mod entries;
mod entry_callbacks;
mod utilities;
mod styles;

use gtk4::*;
use gtk4::prelude::*;
use config::*;
use labels::*;
use buttons::*;
use boxes::*;
use callbacks::*;
use entry_callbacks::*;
use database::*;
use entries::*;
use utilities::*;
use styles::*;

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
	let (header_label, intro_label, tail_label) = main_labels();
	let (label_box, button_box, main_box) = main_boxes();
	let void_box = void_box();
	let (add_item_button, delete_item_button, 
		 query_item_button, show_items_button) = main_buttons();
	let separator = Separator::builder()
		.orientation(Orientation::Horizontal).height_request(5).build();

	/* Connect the button into the associated callbacks. */
	add_item_button.connect_clicked(add_item_callback);
	delete_item_button.connect_clicked(delete_item_callback);
	query_item_button.connect_clicked(query_item_callback);
	show_items_button.connect_clicked(show_items_callback);

	/* Apply the built-in and custom css classes. */
	header_label.set_css_classes(&["title-1"]);
	intro_label.set_css_classes(&["body"]);
	separator_style();
	
	/* Put the widgets into the dedicated boxes. */
	label_box.append(&header_label);
	label_box.append(&separator);
	label_box.append(&intro_label);
	button_box.append(&add_item_button);
	button_box.append(&delete_item_button);
	button_box.append(&query_item_button);
	button_box.append(&show_items_button);
	main_box.append(&label_box);
	main_box.append(&void_box);
	main_box.append(&button_box);
	main_box.append(&tail_label);

	/* Create the main application window. */
	let main_window = ApplicationWindow::builder()
		.application(app).title("Automative Stocking").child(&main_box).build();

	/* Present the main window. */
	main_window.present();
}
 