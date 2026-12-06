pub mod elements;
pub mod foreign_namespaces;
pub mod id_filter;
pub mod relaxng;
pub mod xml_events;
pub mod xml_pipeline;

pub use elements::{
    STANDARD_HTML_ELEMENTS, VOID_ELEMENTS, is_standard_html_element, is_void_element,
};
