/**
 * The labels of the application
 */

use gtk4::*;

use crate::*;

/**
 * Create the header and intrductory labels.
 */
pub fn main_labels() -> (Label, Label)
{
	let header_label = Label::builder()
		.label(MAIN_HEADER)
		.css_name("font-size: 15;")
		.build();

	let intro_label = Label::builder()
		.label(MAIN_INTRO)
		.build();

	(header_label, intro_label)
}
