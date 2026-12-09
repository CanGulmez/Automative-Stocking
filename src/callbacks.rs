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
	let (item_name_box, barkot_box, price_per_item_box,
		 total_item_box, total_price_box, date_box) = entry_boxes();
	let (item_name_label, barkot_label, price_per_item_label,
		 total_item_label, total_price_label, date_label) = entry_labels();
	let (item_name_entry, barkot_entry, price_per_item_entry,
		 total_item_entry, total_price_entry, date_entry) = entries();
	let add_item_button = add_item_entry_button();

	/* Place the entry labels and entry itselfs in the dedicated boxes. */
	item_name_box.append(&item_name_label);
	item_name_box.append(&item_name_entry);
	barkot_box.append(&barkot_label);
	barkot_box.append(&barkot_entry);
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
	barkot_entry.connect_changed(barkot_callback);
	price_per_item_entry.connect_changed(price_per_item_callback);
	total_item_entry.connect_changed(total_item_callback);
	total_price_entry.connect_changed(total_price_callback);
	date_entry.connect_changed(date_callback);
	add_item_button.connect_clicked(add_item_entry_callback);

	/* Put the all entry boxes into the anchestor box. */
	add_item_box.append(&item_name_box);
	add_item_box.append(&barkot_box);
	add_item_box.append(&price_per_item_box);
	add_item_box.append(&total_item_box);
	// add_item_box.append(&total_price_box);
	add_item_box.append(&date_box);
	add_item_box.append(&add_item_button);

	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Add Item to the Stock")
		.child(&add_item_box)
		.resizable(false)
		.build();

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
	let barkot_entry = barkot_entry();
	let barkot_entry_label = barkot_entry_label();
	let barkot_entry_box = barkot_entry_box();
	let delete_item_button = delete_item_entry_button();

	/* Connect the entry rows and the button with the signal functions. */
	barkot_entry.connect_changed(barkot_callback);
	delete_item_button.connect_clicked(delete_item_entry_callback);

	/* Put the boxed hierarcially. */
	barkot_entry_box.append(&barkot_entry_label);
	barkot_entry_box.append(&barkot_entry);
	delete_item_box.append(&barkot_entry_box);
	delete_item_box.append(&delete_item_button);

	/* Create a new sub-window for this button. */
	let delete_item_window = Window::builder()
		.title("Delete Item from the Stock")
		.resizable(false)
		.child(&delete_item_box)
		.build();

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
	let barkot_entry = barkot_entry();
	let barkot_entry_label = barkot_entry_label();
	let barkot_entry_box = barkot_entry_box();
	let query_item_button = query_item_entry_button();

	/* Connect the entry rows and the button with the signal functions. */
	barkot_entry.connect_changed(barkot_callback);
	query_item_button.connect_clicked(query_item_entry_callback);

	/* Put the boxed hierarcially. */
	barkot_entry_box.append(&barkot_entry_label);
	barkot_entry_box.append(&barkot_entry);
	query_item_box.append(&barkot_entry_box);
	query_item_box.append(&query_item_button);

	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Query Item in the Stock")
		.child(&query_item_box)
		.resizable(false)
		.build();

	/* Present the window. */
	add_item_window.present();
}

/**
 * Define the 'Show Items' button callback.
 */
pub fn show_items_callback(_button: &Button)
{
	/* Create the window parent box. */
	let _show_items_box = show_items_box();

	/* Open the database and then get the all item rows. */
	let conn = db_open();
	let stockings = db_get(&conn);

	println!("All item fetched from the database:");
	for stocking in stockings
	{
		println!("\titem_name:\t {}", stocking.item_name);
		println!("\tbarkot:\t\t {}", stocking.barkot);
		println!("\tprice_per_item:\t {}", stocking.price_per_item);
		println!("\ttotal_item:\t {}", stocking.total_item);
		println!("\ttotal_price:\t {}", stocking.total_price);
		println!("\tdate:\t\t {}", stocking.date);
		println!("");
	}

	/* ColumnView implementation is gonna be here... */

	/* Close the open database connection. */
	db_close(conn);
	
	/* Create a new sub-window for this button. */
	let add_item_window = Window::builder()
		.title("Show Items of the Stock")
		.default_height(300)
		.default_width(400)
		.build();

	/* Present the window. */
	add_item_window.present();
}

/*******************************************************************/
/*******************************************************************/

/**
 * Define the 'Add Item' entry button callback.
 */
fn add_item_entry_callback(_button: &Button)
{
	/* Get the item properties locally. */
	// let item_name = unsafe { ITEM_NAME_VALUE };
	let item_name = "item_name".to_string();
	let barkot = unsafe { BARKOT_VALUE };
	let price_per_item = unsafe { PRICE_PER_ITEM_VALUE };
	let total_item = unsafe { TOTAL_ITEM_VALUE };
	let total_price = total_item as f32 * price_per_item;
	// let date = unsafe { DATE_VALUE };
	let date = "date".to_string();
	let current;

	/* Open the database connection. */
	let conn = db_open();

	/* Panic if the any item property is invalid for the database. */
	if item_name == "" || barkot == 0 || price_per_item == 0.0 ||
	   total_item == 0 || date == ""
	{
		panic!("Got incorrent (or missing) item properties.");
	}

	/* Print the item propeties. */
	println!("New item added into the database:");
	println!("\titem_name:\t {}", item_name);
	println!("\tbarkot:\t\t {}", barkot);
	println!("\tprice_per_item:\t {}", price_per_item);
	println!("\ttotal_item:\t {}", total_item);
	println!("\ttotal_price:\t {}", total_price);
	println!("\tdate:\t\t {}", date);
	println!("");

	/* If the item is currently in the database (according 
	   to the barkot no), just update the item properties... */
	if db_is_barkot(&conn, barkot)
	{
		/* Get the current total item from the database. */
		current = db_get_total_item(&conn, barkot);

		db_set_item_name(&conn, item_name, barkot);
		db_set_price_per_item(&conn, price_per_item, barkot);
		db_set_total_item(&conn, total_item + current, barkot);
		db_set_total_price(&conn, barkot);
		db_set_date(&conn, date, barkot);
	}
	/* If it is not in there, add it as a new item into the database. */
	else
	{
		db_add(&conn, item_name, barkot, price_per_item, total_item, date);
	}
	/* Close the open database connections. */
	db_close(conn);
}

/**
 * Define the 'Delete Item' entry button callback.
 */
pub fn delete_item_entry_callback(_button: &Button)
{
	let barkot = unsafe { BARKOT_VALUE };
	let conn;

	/* Open the database connection. */
	conn = db_open();

	/* Check the existance of the barkot. */
	if !db_is_barkot(&conn, barkot)
	{
		panic!("Wrong barkot");
	}
}

/**
 * Define the 'Query Item' entry button callback.
 */
pub fn query_item_entry_callback(_button: &Button)
{
	let barkot = unsafe { BARKOT_VALUE };
	let conn;

	/* Open the database connection. */
	conn = db_open();

	/* Check the existance of the barkot. */
	if !db_is_barkot(&conn, barkot)
	{
		panic!("Wrong barkot");
	}
}