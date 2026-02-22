//! SelectValue component implementation.

use dioxus::prelude::*;
use crate::select::context::{AnySelectContext, use_any_select_context};

use super::super::context::SelectContext;

/// The props for the [`SelectValue`] component
#[derive(Props, Clone, PartialEq)]
pub struct SelectValueProps {
    /// Additional attributes for the value element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # SelectValue
///
/// The trigger button for the [`Select`](super::select::Select) component which controls if the [`SelectList`](super::list::SelectList) is rendered.
///
/// This must be used inside a [`Select`](super::select::Select) component.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::select::{
///     Select, SelectGroup, SelectGroupLabel, SelectItemIndicator, SelectList, SelectOption,
///     SelectTrigger, SelectValue,
/// };
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Select::<String> {
///             placeholder: "Select a fruit...",
///             SelectTrigger {
///                 aria_label: "Select Trigger",
///                 width: "12rem",
///                 SelectValue {}
///             }
///             SelectList {
///                 aria_label: "Select Demo",
///                 SelectGroup {
///                     SelectGroupLabel { "Fruits" }
///                     SelectOption::<String> {
///                         index: 0usize,
///                         value: "apple",
///                         "Apple"
///                         SelectItemIndicator { "✔️" }
///                     }
///                     SelectOption::<String> {
///                         index: 1usize,
///                         value: "banana",
///                         "Banana"
///                         SelectItemIndicator { "✔️" }
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
///
/// ## Styling
///
/// The [`SelectValue`] component defines a span with a `data-placeholder` attribute if a placeholder is set.
#[component]
pub fn SelectValue(props: SelectValueProps) -> Element {
    let ctx = use_any_select_context();

    let display_text = use_memo(move || {
        match &ctx {
            AnySelectContext::Single(c) => {
                let val_ref = c.value.read();
                if let Some(val) = val_ref.as_ref() {
                    let opts = c.options.read();
                    opts.iter()
                        .find(|opt| &opt.value == val)
                        .map(|opt| opt.text_value.clone())
                        .unwrap_or_else(|| (c.placeholder)())
                } else {
                    (c.placeholder)()
                }
            },
            AnySelectContext::Multi(c) => {
                let vals_ref = c.values.read();
                if vals_ref.is_empty() {
                    (c.placeholder)()
                } else {
                    let opts = c.options.read();
                    let labels: Vec<String> = vals_ref.iter().map(|v| {
                        opts.iter()
                            .find(|opt| &opt.value == v)
                            .map(|opt| opt.text_value.clone())
                            .unwrap_or_else(|| String::from("...")) 
                    }).collect();                    
                    labels.join(", ")
                }
            }
        }
    });

    let is_empty = match &ctx {
        AnySelectContext::Single(c) => c.value.read().is_none(),
        AnySelectContext::Multi(c) => c.values.read().is_empty(),
    };

    rsx! {
        span {
            "data-placeholder": is_empty,
            style: "pointer-events: none;",
            ..props.attributes,
            "{display_text}"
        }
    }
}