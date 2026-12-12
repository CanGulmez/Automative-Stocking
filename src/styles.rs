/**
 * The custom CSS styles of the application
 */

use gtk4::*;

/**
 * Create the custom css class for the separator.
 */
pub fn separator_style()
{
	let provider = CssProvider::new();
	
	provider.load_from_string("
		separator {
			background-color: currentColor;
		}
	");
	style_context_add_provider_for_display(
		&gdk::Display::default().unwrap(), 
		&provider, 
		STYLE_PROVIDER_PRIORITY_APPLICATION);
}