/**
 * The entry rows of the applications
 */

use gtk4::*;
use crate::*;

/**
 * Create the generic entry widget.
 */
fn __entry(placeholder: &str) -> Entry
{
	Entry::builder().editable(true).placeholder_text(placeholder)
		.width_request(ENTRY_BOX_WIDTH).build()
}

/**
 * Create the barcode entry.
 */
pub fn barcode_entry() -> Entry
{
	__entry("e.g. 123456")
}

/**
 * Create the all required entries.
 */
pub fn entries() -> (Entry, Entry, Entry, Entry, Entry, Entry)
{
	(__entry("e.g. Camera"), 
	 __entry("e.g. 123456"), 
	 __entry("e.g. 100.0 (in TL)"),
	 __entry("e.g. 50"), 
	 __entry("e.g. 5000.0 (auto-calculated)"),
	 __entry("e.g. 04-12-26 (auto-calculated)"))
}

