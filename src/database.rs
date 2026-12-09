#![allow(unused)]

/**
 * The database connection of the application
 */

use rusqlite::*;
use std::fs;
use crate::*;

/**
 * Open the database entity and create the required table if
 * it is not created.
 */
pub fn db_open() -> Connection
{
	let conn = Connection::open(DB_PATH).unwrap();

	conn.execute_batch(
		"CREATE TABLE IF NOT EXISTS Stocking (
		item_name TEXT NOT NULL,
		barkot INTEGER NOT NULL,
		price_per_item FLOAT NOT NULL,
		total_item INTEGER NOT NULL,
		total_price FLOAT NOT NULL,
		date TEXT NOT NULL);"
	).unwrap();

	conn
}

/**
 * Close the open database connection.
 */
pub fn db_close(conn: Connection) -> ()
{
	Connection::close(conn).unwrap();
}

/**
 * Check the database entity existance.
 */
pub fn db_remove()
{
	if fs::exists(DB_PATH).unwrap()
	{
		fs::remove_file(DB_PATH).unwrap();
	}
}

/**
 * Add the new item into the database with the given properties.
 */
pub fn db_add(conn: &Connection, item_name: String, barkot: u32, 
			  price_per_item: f32, total_item: u32, date: String)
{
	conn.execute(
		"INSERT INTO Stocking (item_name, barkot, price_per_item, 
		total_item, total_price, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
		params![item_name, barkot, price_per_item, total_item, 
		price_per_item * total_item as f32, date]).unwrap();	
}

/**
 * Get the all properties of the all items.
 */
pub fn db_get(conn: &Connection) -> Vec<Stocking>
{
	let mut stockings: Vec<Stocking> = Vec::new();

	/* Prepare the SQL statement. */
	let mut stmt = conn.prepare("SELECT item_name, barkot, 
		price_per_item, total_item, total_price, date FROM Stocking").unwrap();
	
	/* Map the statement into the Stocking data structure. */
	let mapped = stmt.query_map(params![], |row| {
		Ok(Stocking {
			item_name: row.get(0).unwrap(),
			barkot: row.get(1).unwrap(),
			price_per_item: row.get(2).unwrap(),
			total_item: row.get(3).unwrap(),
			total_price: row.get(4).unwrap(),
			date: row.get(5).unwrap()
		})
	}).unwrap();

	/* Iterate each stocking row and then append it. */
	for stocking in mapped
	{
		let stock = stocking.unwrap();
		stockings.push(stock);
	}
	stockings
}

/**
 * Check the item name whether it is in the database or not.
 */
pub fn db_is_item_name(conn: &Connection, item_name: String) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.item_name == item_name
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Check the barkot whether it is in the database or not.
 */
pub fn db_is_barkot(conn: &Connection, barkot: u32) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.barkot == barkot
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Check the price per item whether it is in the database or not.
 */
pub fn db_is_price_per_item(conn: &Connection, price_per_item: f32) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.price_per_item == price_per_item
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Check the total item whether it is in the database or not.
 */
pub fn db_is_total_item(conn: &Connection, total_item: u32) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.total_item == total_item
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Check the total price whether it is in the database or not.
 */
pub fn db_is_total_price(conn: &Connection, total_price: f32) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.total_price == total_price
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Check the date whether it is in the database or not.
 */
pub fn db_is_date(conn: &Connection, date: String) -> bool
{
	let stockings = db_get(conn);
	let mut is_in = false;

	for stocking in stockings
	{
		if stocking.date == date
		{
			is_in = true;
			break;
		}
	}
	is_in
}

/**
 * Get the item name from the database.
 */
pub fn db_get_item_name(conn: &Connection, barkot: u32) -> String
{
	conn.query_row("SELECT item_name FROM Stocking WHERE barkot = ?1", 
		params![barkot], |row| row.get(0)).unwrap()
}

/**
 * Get the price per item from the database.
 */
pub fn db_get_price_per_item(conn: &Connection, barkot: u32) -> f32
{
	conn.query_row("SELECT price_per_item FROM Stocking WHERE barkot = ?1", 
		params![barkot], |row| row.get(0)).unwrap()
}

/**
 * Get the total item from the database.
 */
pub fn db_get_total_item(conn: &Connection, barkot: u32) -> u32
{
	conn.query_row("SELECT total_item FROM Stocking WHERE barkot = ?1", 
		params![barkot], |row| row.get(0)).unwrap()
}

/**
 * Get the total price from the database.
 */
pub fn db_get_total_price(conn: &Connection, barkot: u32) -> f32
{
	conn.query_row("SELECT total_price FROM Stocking WHERE barkot = ?1", 
		params![barkot], |row| row.get(0)).unwrap()
}

/**
 * Get the date from the database.
 */
pub fn db_get_date(conn: &Connection, barkot: u32) -> String
{
	conn.query_row("SELECT date FROM Stocking WHERE barkot = ?1", 
		params![barkot], |row| row.get(0)).unwrap()
}

/**
 * Update the item name in the database.
 */
pub fn db_set_item_name(conn: &Connection, item_name: String, barkot: u32)
{
	conn.execute("UPDATE Stocking SET item_name = ?1 WHERE barkot = ?2", 
		params![item_name, barkot]).unwrap();
}

/**
 * Update the price per item in the database.
 */
pub fn db_set_price_per_item(conn: &Connection, price_per_item: f32, barkot: u32)
{
	conn.execute("UPDATE Stocking SET price_per_item = ?1 WHERE barkot = ?2", 
		params![price_per_item, barkot]).unwrap();
}

/**
 * Update the total item in the database.
 */
pub fn db_set_total_item(conn: &Connection, total_item: u32, barkot: u32)
{
	conn.execute("UPDATE Stocking SET total_item = ?1 WHERE barkot = ?2", 
		params![total_item, barkot]).unwrap();
}

/**
 * Update the total price in the database.
 */
pub fn db_set_total_price(conn: &Connection, barkot: u32)
{
	let price_per_item = db_get_price_per_item(&conn, barkot);
	let total_item = db_get_total_item(&conn, barkot);

	conn.execute("UPDATE Stocking SET total_price = ?1 WHERE barkot = ?2", 
		params![price_per_item * total_item as f32, barkot]).unwrap();
}

/**
 * Update the date in the database.
 */
pub fn db_set_date(conn: &Connection, date: String, barkot: u32)
{
	conn.execute("UPDATE Stocking SET date = ?1 WHERE barkot = ?2", 
		params![date, barkot]).unwrap();
}

/**
 * Delete the row from the database.
 */
pub fn db_delete(conn: &Connection, barkot: u32)
{
	conn.execute("DELETE FROM Stocking WHERE barkot = ?1", 
		params![barkot]).unwrap();
}
