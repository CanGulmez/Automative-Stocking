/**
 * The labels of the application
 */

use gtk4::*;
use crate::*;

/**
 * Create the generic label widget.
 */
fn __label(label: &str) -> Label
{
	Label::builder().label(label).build()
}

/**
 * Create the header and intrductory labels.
 */
pub fn main_labels() -> (Label, Label, Label)
{
	(__label(MAIN_HEADER), __label(MAIN_DESC), __label(MAIN_TAIL))
}

/**
 * Create the barkot entry label.
 */
pub fn barkot_entry_label() -> Label
{
	__label("Barkot No:\t")
}

/**
 * Create the entry labels.
 */
pub fn entry_labels() -> (Label, Label, Label, Label, Label, Label)
{
	(__label("Item Name:\t"), __label("Barkot No:\t"), 
	 __label("Price per Item:\t"), __label("Total Item:\t"), 
	 __label("Total Price:\t"), __label("Date:\t\t"))
}
