/**
 * The entry field callbacks of the application
 */

use gtk4::*;
use crate::*;

/**
 * Define the 'Item Name' property callback.
 */
pub fn item_name_callback(entry: &Entry)
{
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { ITEM_NAME_VALUE = entry.text().to_string(); }
}

/**
 * Define the 'Barkot' property callback.
 */
pub fn barkot_callback(entry: &Entry)
{
	let text = entry.text().to_string();
	let mut barkot = 0;

	if text != ""
	{
		match text.parse::<u32>()
		{
			Ok(value) => barkot = value,
			Err(_err) => ()
		}
	}
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { BARKOT_VALUE = barkot; }
}

/**
 * Define the 'Price per Item' property callback.
 */
pub fn price_per_item_callback(entry: &Entry)
{
	let text = entry.text().to_string();
	let mut price_per_item = 0.0;

	if text != ""
	{
		match text.parse::<f32>()
		{
			Ok(value) => price_per_item = value,
			Err(_err) => ()
		}
	}
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { PRICE_PER_ITEM_VALUE = price_per_item; }
}

/**
 * Define the 'Total Item' property callback.
 */
pub fn total_item_callback(entry: &Entry)
{
	let text = entry.text().to_string();
	let mut total_item = 0;

	if text != ""
	{
		match text.parse::<u32>()
		{
			Ok(value) => total_item = value,
			Err(_err) => ()
		}
	}
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { TOTAL_ITEM_VALUE = total_item; }
}

/**
 * Define the 'Total Price' property callback.
 */
pub fn total_price_callback(entry: &Entry)
{
	let text = entry.text().to_string();
	let mut total_price = 0.0;

	if text != ""
	{
		match text.parse()
		{
			Ok(value) => total_price = value,
			Err(_err) => ()
		}
	}
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { TOTAL_PRICE_VALUE = total_price; }
}

/**
 * Define the 'Date' property callback.
 */
pub fn date_callback(entry: &Entry)
{
	/* Mutable static accessing is UNSAFE operation. */
	unsafe { DATE_VALUE = entry.text().to_string(); }	
}
