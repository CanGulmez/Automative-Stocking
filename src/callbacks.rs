/**
 * The callback of the application
 */

use crate::*;

/**
 * Define the 'Add Item' button callback.
 */
pub fn add_item_callback(_button: &Button)
{
	/* Create the window parent box. */
	let add_item_box = add_item_box();

	/* Create the dedicated entry boxes, labels, entry itselfs, and buttons. */
	let (item_name_box, barcode_box, price_per_item_box,
		 total_item_box, total_price_box, date_box) = entry_boxes();
	let (item_name_label, barcode_label, price_per_item_label,
		 total_item_label, total_price_label, date_label) = entry_labels();
	let (item_name_entry, barcode_entry, price_per_item_entry,
		 total_item_entry, total_price_entry, date_entry) = entries();
	let add_item_button = add_item_entry_button();

	/* Place the entry labels and entry itselfs in the dedicated boxes. */
	item_name_box.append(&item_name_label);
	item_name_box.append(&item_name_entry);
	barcode_box.append(&barcode_label);
	barcode_box.append(&barcode_entry);
	price_per_item_box.append(&price_per_item_label);
	price_per_item_box.append(&price_per_item_entry);
	total_item_box.append(&total_item_label);
	total_item_box.append(&total_item_entry);
	total_price_box.append(&total_price_label);
	total_price_box.append(&total_price_entry);
	date_box.append(&date_label);
	date_box.append(&date_entry);

	/* Connect the entry rows and the button with the signal functions. */
	item_name_entry.connect_changed(item_name_callback);
	barcode_entry.connect_changed(barcode_callback);
	price_per_item_entry.connect_changed(price_per_item_callback);
	total_item_entry.connect_changed(total_item_callback);
	total_price_entry.connect_changed(total_price_callback);
	date_entry.connect_changed(date_callback);
	add_item_button.connect_clicked(add_item_entry_callback);

	/* Set the current date as a default placeholder for date entry. */
	date_entry.set_text(get_date().as_str());

	/* Put the all entry boxes into the anchestor box. */
	add_item_box.append(&item_name_box);
	add_item_box.append(&barcode_box);
	add_item_box.append(&price_per_item_box);
	add_item_box.append(&total_item_box);
	// add_item_box.append(&total_price_box);
	add_item_box.append(&date_box);
	add_item_box.append(&add_item_button);

	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Add Item to the Stock").child(&add_item_box)
		.resizable(false).build();

	/* Present the window. */
	add_item_window.present();
}

/**
 * Define the 'Delete Item' button callback.
 */
pub fn delete_item_callback(_button: &Button)
{
	/* Create the required all UI widgets. */
	let delete_item_box = delete_item_box();
	let barcode_entry = barcode_entry();
	let barcode_entry_label = barcode_entry_label();
	let barcode_entry_box = barcode_entry_box();
	let delete_item_button = delete_item_entry_button();

	/* Connect the entry rows and the button with the signal functions. */
	barcode_entry.connect_changed(barcode_callback);
	delete_item_button.connect_clicked(delete_item_entry_callback);

	/* Put the boxed hierarcially. */
	barcode_entry_box.append(&barcode_entry_label);
	barcode_entry_box.append(&barcode_entry);
	delete_item_box.append(&barcode_entry_box);
	delete_item_box.append(&delete_item_button);

	/* Create a new sub-window for this button. */
	let delete_item_window = Window::builder()
		.title("Delete Item from the Stock").resizable(false)
		.child(&delete_item_box).build();

	/* Present the window. */
	delete_item_window.present();
}

/**
 * Define the 'Query Item' button callback.
 */
pub fn query_item_callback(_button: &Button)
{
	/* Create the required all UI widgets. */
	let query_item_box = query_item_box();
	let barcode_entry = barcode_entry();
	let barcode_entry_label = barcode_entry_label();
	let barcode_entry_box = barcode_entry_box();
	let query_item_button = query_item_entry_button();

	/* Connect the entry rows and the button with the signal functions. */
	barcode_entry.connect_changed(barcode_callback);
	query_item_button.connect_clicked(query_item_entry_callback);

	/* Put the boxed hierarcially. */
	barcode_entry_box.append(&barcode_entry_label);
	barcode_entry_box.append(&barcode_entry);
	query_item_box.append(&barcode_entry_box);
	query_item_box.append(&query_item_button);

	/* Create a new sub-window for this button. */
	let query_item_window = Window::builder()
		.title("Query Item in the Stock").child(&query_item_box)
		.resizable(false).build();

	/* Present the window. */
	query_item_window.present();
}

/**
 * Define the 'Show Items' button callback.
 */
pub fn show_items_callback(_button: &Button)
{
	/* Open the database and then get the all item rows. */
	let conn = db_open();
	let stockings = db_get(&conn);

	/* Close the open database connection. */
	db_close(conn);

	/* Create the list store and then put the item properties into there. */
	let store = gio::ListStore::new::<glib::BoxedAnyObject>();
	for stocking in stockings
	{
		store.append(&glib::BoxedAnyObject::new(stocking));
	}

	/* Create the selection area and then main column view area. */
	let selection = SingleSelection::new(Some(store));
	let view = ColumnView::builder()
		.model(&selection).show_row_separators(true)
		.show_column_separators(true).build();

	/* Add the columns into that column view area. */
	add_column(&view, "Item Name", |s| s.item_name.clone());
	add_column(&view, "Barcode", |s| s.barcode.to_string());
	add_column(&view, "Price per Item (TL)", |s| format!("{:.4}", s.price_per_item));
	add_column(&view, "Total Item", |s| s.total_item.to_string());
	add_column(&view, "Total Price (TL)", |s| format!("{:.4}", s.total_price));
	add_column(&view, "Date", |s| s.date.clone());

	/* Create the scrollable area to show the all items and its properties. */
	let scrolled = ScrolledWindow::builder()
		.child(&view)
		.hexpand(true)
		.vexpand(true)
		.build();
	
	/* Create a new sub-window for this button. */
	let show_items_window = Window::builder()
		.title("Show Items of the Stock")
		.child(&scrolled).maximized(true).build();

	/* Present the window. */
	show_items_window.present();
}

/*************************************************************************************************/
/*************************************************************************************************/
/*************************************************************************************************/
/*************************************************************************************************/

/**
 * Define the 'Add/Update Item' entry button callback.
 */
fn add_item_entry_callback(button: &Button)
{
	let s = stocking_from_global(); /* get the item properties */
	let conn = db_open(); /* open the database connection */
	let window = button.root().and_downcast::<Window>(); /* get the  parent window */
	let message;

	/* Alert dialog if the any item property is invalid for the database. */
	if s.item_name.is_empty() || s.barcode.is_empty() || s.price_per_item == 0.0 ||
	   s.total_item == 0 || s.date.is_empty()
	{
		alert_dialog(window.as_ref(), "\nTyped the incorrect or missing user input/s.\n");
	}
	else
	{
		/* If the item is currently in the database (according to the barcode no), 
		   just update the item properties... */
		if db_is_barcode(&conn, &s.barcode)
		{
			message = "The item updated in the database which have the following properties:";
			db_set_item_name(&conn, &s.item_name, &s.barcode);
			db_set_price_per_item(&conn, s.price_per_item, &s.barcode);
			db_set_total_item(&conn, s.total_item, &s.barcode);
			db_set_total_price(&conn, &s.barcode);
			db_set_date(&conn, &s.date, &s.barcode);
		}
		/* If it is not in there, add it as a new item into the database. */
		else
		{
			message = "The new item added to the database which have the following properties:";
			db_add(&conn, &s.item_name, &s.barcode, s.price_per_item, s.total_item, &s.date);
		}
		/* Put the informative item window that shows the recored item entity. */
		alert_dialog(window.as_ref(),
			format!("{}\n\n{}", message, item_string_from_db(&conn, &s.barcode)).as_str());

		/* Close the open database connections. */
		db_close(conn);
	}
}

/**
 * Define the 'Delete Item' entry button callback.
 */
pub fn delete_item_entry_callback(button: &Button)
{
	let s = stocking_from_global() /* get the item properties */;
	let conn = db_open(); /* open the database connection */
	let window = button.root().and_downcast::<Window>(); /* get the parent window */
	let message = "The item deleted from the database which have the following properties:";

	/* Check the existance of the barcode... */
	if !db_is_barcode(&conn, &s.barcode)
	{
		alert_dialog(window.as_ref(), "\nTyped the incorrect barcode.\n");
	}
	/* If exists, delete its row from the database. */
	else
	{
		alert_dialog(window.as_ref(),
			format!("{}\n\n{}", message, item_string_from_db(&conn, &s.barcode)).as_str());

		db_delete(&conn, &s.barcode);
	}
	/* Close the database connection. */
	db_close(conn);
}

/**
 * Define the 'Query Item' entry button callback.
 */
pub fn query_item_entry_callback(button: &Button)
{
	let s = stocking_from_global() /* get the item properties */;
	let conn = db_open(); /* open the database connection */
	let window = button.root().and_downcast::<Window>(); /* get the parent window */
	let message = "The item queried from the database which have the following properties:";

	/* Check the existance of the barcode... */
	if !db_is_barcode(&conn, &s.barcode)
	{
		alert_dialog(window.as_ref(), "\nTyped the incorrect barcode.\n");
	}
	else
	{
		alert_dialog(window.as_ref(),
			format!("{}\n\n{}", message, item_string_from_db(&conn, &s.barcode)).as_str());
	}
	/* Close the database connection. */
	db_close(conn);
}