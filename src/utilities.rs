/**
 * Some useful utilities of the application
 */

use gtk4::*;
use crate::*;
use std::ptr::*;
use rusqlite::*;

/**
 * Get the absolute path of the database connection.
 */
pub fn get_db_path(name: &str) -> String
{
	let path_buf = std::fs::canonicalize(name).unwrap();
	let path = path_buf.to_str();

	match path
	{
		Some(abspath) => abspath.to_string(),
		None => String::from(".")
	}
}

/**
 * Create the 'Stocking' struct from the global property values.
 */
pub fn stocking_from_global() -> Stocking
{
	Stocking {
		item_name: unsafe { (*addr_of!(ITEM_NAME_VALUE)).clone() },
		barcode: unsafe { (*addr_of!(BARCODE_VALUE)).clone() },
		price_per_item: unsafe { PRICE_PER_ITEM_VALUE },
		total_item: unsafe { TOTAL_ITEM_VALUE },
		total_price: unsafe { TOTAL_PRICE_VALUE },
		date: unsafe { (*addr_of!(DATE_VALUE)).clone() }
	}
}

/**
 * Create the 'Stocking' struct from the database.
 */
pub fn stocking_from_db(conn: &Connection, barcode: &String) -> Stocking
{
	Stocking {
		item_name: db_get_item_name(conn, barcode),
		barcode: barcode.clone(),
		price_per_item: db_get_price_per_item(conn, barcode),
		total_item: db_get_total_item(conn, barcode),
		total_price: db_get_total_price(conn, barcode),
		date: db_get_date(conn, barcode)
	}
}

/**
 * Print the item properties of global values
 */
pub fn item_string_from_global(s: &Stocking) -> String
{
	format!(
		"Item name:\t {}\nBarcode:\t {}\nPrice per item:\t {} TL\nTotal item:\t {}\nTotal price:\t {} TL\nDate:\t\t {}\n",
		s.item_name, s.barcode, s.price_per_item, s.total_item, s.total_price, s.date)
}

/**
 * Print the item properties of database
 */
pub fn item_string_from_db(conn: &Connection, barcode: &String) -> String
{
	let s = stocking_from_db(conn, barcode);

	format!(
		"Item name:\t {}\nBarcode:\t {}\nPrice per item:\t {} TL\nTotal item:\t {}\nTotal price:\t {} TL\nDate:\t\t {}\n",
		s.item_name, s.barcode, s.price_per_item, s.total_item, s.total_price, s.date)
}

/**
 * Get the current local date.
 */
pub fn get_date() -> String
{
	let date = glib::DateTime::now_local().unwrap();
	format!("{}-{}-{}", date.day_of_month(), date.month(), date.year())
}

/**
 * Create the alert dialog for the informative messages.
 */
pub fn alert_dialog(parent: Option<&Window>, detail: &str)
{
	let dialog = AlertDialog::builder()
		.modal(true).message("Info").detail(detail)
		.buttons(["Ok"]).default_button(0).build();

	dialog.show(parent);
}

/**
 * Create the new column into the ColumnView tables. 
 */
pub fn add_column<F>(view: &ColumnView, title: &str, getter: F)
	where F: Fn(&Stocking) -> String + 'static
{
	let factory = SignalListItemFactory::new();

	factory.connect_setup(|_, item| {
		let item = item.downcast_ref::<ListItem>().unwrap();
		let label = Label::builder()
			.xalign(0.0)
			.margin_start(6).margin_end(6)
			.margin_top(4).margin_bottom(4)
			.build();
		item.set_child(Some(&label));	
	});

	factory.connect_bind(move |_, item| {
		let item = item.downcast_ref::<ListItem>().unwrap();
		let obj = item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
		let label = item.child().and_downcast::<Label>().unwrap();
		let stocking = obj.borrow::<Stocking>();
		label.set_label(&getter(&stocking));
	});

	let column = ColumnViewColumn::new(Some(title), Some(factory));
	column.set_resizable(true);
	column.set_expand(true);
	view.append_column(&column);
}
