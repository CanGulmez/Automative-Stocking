#![allow(unused)]

/**
 * The definitions and configurations of the application
 */

/* Application ID */
pub const APP_ID: &str = "org.gtk_rs.AutomativeStocking";

/* The header and introductory label contents */
pub const MAIN_HEADER: &str = "Automative Stocking";
pub const MAIN_INTRO: &str = "
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";

/* Spacing and margin for boxes */
pub const LABEL_SPACING: i32 = 10;
pub const LABEL_MARGIN: i32 = 0;
pub const BUTTON_SPACING: i32 = LABEL_SPACING;
pub const BUTTON_MARGIN: i32 = 10;
pub const MAIN_SPACING: i32 = 0;
pub const MAIN_MARGIN: i32 = 50;

/* Heights and widths for buttons */
pub const BUTTON_HEIGHT: i32 = 30;
pub const BUTTON_WIDTH: i32 = 120;

/* Definitions for database connection */
pub const DB_PATH: &str = "db/stocking.db";

/* Database property global values */
pub static mut ITEM_NAME_VALUE: &'static str = "";
pub static mut BARKOT_VALUE: u32 = 0;
pub static mut PRICE_PER_ITEM_VALUE: f32 = 0.0;
pub static mut TOTAL_ITEM_VALUE: u32 = 0;
pub static mut TOTAL_PRICE_VALUE: f32 = 0.0;
pub static mut DATE_VALUE: &'static str = "";

/* The database table structure */
pub struct Stocking
{
	pub item_name: String,
	pub barkot: u32,
	pub price_per_item: f32,
	pub total_item: u32,
	pub total_price: f32,
	pub date: String
}

/* Entry row properties */
pub const ENTRY_BOX_SPACING: i32 = 5;
pub const ENTRY_BOX_MARGIN: i32 = 0;
pub const ENTRY_BOX_WIDTH: i32 = 500;

/* Sub-window properties */
pub const SUBWINDOW_SPACING: i32 = 5;
pub const SUBWINDOW_MARGIN: i32 = 10;
