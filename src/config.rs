/**
 * The definitions and configurations of the application
 */

use crate::*;

/* Application ID */
pub const APP_ID: &str = "org.gtk_rs.AutomativeStocking";

/* The header and introductory label contents */
pub const MAIN_HEADER: &str = "Automative Stocking";
pub const MAIN_DESC: &str = "
This is the automative stocking application to track the automative 
components with its features. The application will interact with the 
SQLite database for the item records. The user can add/update a
new item, delete the one that is in the database, query the record
existance and display the all recorded components in form of table
like as in Excel's spreadsheets.";
pub const MAIN_TAIL: &str = "\n© 2026 All rights reserved";

/* Spacing and margin for boxes */
pub const LABEL_SPACING: i32 = 5;
pub const LABEL_MARGIN: i32 = 0;
pub const BUTTON_SPACING: i32 = LABEL_SPACING;
pub const BUTTON_MARGIN: i32 = 0;
pub const MAIN_SPACING: i32 = 0;
pub const MAIN_MARGIN: i32 = 20;

/* Heights and widths for buttons */
pub const BUTTON_HEIGHT: i32 = 40;
pub const BUTTON_WIDTH: i32 = 150;

/* Void box properties */
pub const VOID_BOX_MIN_HEIGHT: i32 = 200;

/* Definitions for database connection */
pub const DB_PATH: &str = "/home/can/MyDrive/projects/Stocking/db/stocking.db";

/* Database property global values */
pub static mut ITEM_NAME_VALUE: String = String::new();
pub static mut BARCODE_VALUE: String = String::new();
pub static mut PRICE_PER_ITEM_VALUE: f32 = 0.0;
pub static mut TOTAL_ITEM_VALUE: u32 = 0;
pub static mut TOTAL_PRICE_VALUE: f32 = 0.0;
pub static mut DATE_VALUE: String = String::new();

/* The database table structure */
pub struct Stocking
{
	pub item_name: String,
	pub barcode: String,
	pub price_per_item: f32,
	pub total_item: u32,
	pub total_price: f32,
	pub date: String
}

/* Entry row properties */
pub const ENTRY_BOX_SPACING: i32 = 5;
pub const ENTRY_BOX_MARGIN: i32 = 0;
pub const ENTRY_BOX_WIDTH: i32 = 400;

/* Sub-window properties */
pub const SUBWINDOW_SPACING: i32 = 5;
pub const SUBWINDOW_MARGIN: i32 = 10;
