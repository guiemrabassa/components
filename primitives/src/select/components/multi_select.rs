//! Main Multi Select component implementation.

use core::panic;
use std::time::Duration;

use crate::{select::context::{MultiSelectContext, RcPartialEqValue}, use_controlled, use_effect};
use dioxus::prelude::*;
use dioxus_core::Task;

use super::super::context::SelectContext;
use crate::focus::use_focus_provider;

/// Props for the MultiSelect component
#[derive(Props, Clone, PartialEq)]
pub struct MultiSelectProps<T: Clone + PartialEq + 'static = String> {
    /// The controlled value of the select (list of selected items)
    #[props(default)]
    pub value: ReadSignal<Option<Vec<T>>>,

    /// The default value of the select
    #[props(default)]
    pub default_value: Vec<T>,

    /// Callback when the value changes
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,

    /// Whether the select is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Name of the select for form submission
    #[props(default)]
    pub name: ReadSignal<String>,

    /// Optional placeholder text
    #[props(default = ReadSignal::new(Signal::new(String::from("Select options"))))]
    pub placeholder: ReadSignal<String>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Timeout in milliseconds before clearing typeahead buffer
    #[props(default = ReadSignal::new(Signal::new(Duration::from_millis(1000))))]
    pub typeahead_timeout: ReadSignal<Duration>,

    /// Additional attributes for the select element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the Select component
    pub children: Element,
}


/// # MultiSelect
///
/// The `MultiSelect` component allows users to choose multiple options from a list.
///
/// ## Example
/// ```rust
/// MultiSelect::<String> {
///     placeholder: "Select fruits...",
///     on_value_change: move |vals| println!("Selected: {:?}", vals),
///     SelectTrigger { ... }
///     SelectList {
///         SelectOption { value: "apple", "Apple" }
///         SelectOption { value: "banana", "Banana" }
///     }
/// }
/// ```
#[component]
pub fn MultiSelect<T: Clone + PartialEq + 'static>(props: MultiSelectProps<T>) -> Element {
    // 1. Handle controlled state (Vec<T>)
    let (values_signal, set_values_internal) =
        use_controlled(props.value, props.default_value, props.on_value_change);

    let open = use_signal(|| false);
    let mut typeahead_buffer = use_signal(String::new);
    let options = use_signal(Vec::default);
    let adaptive_keyboard = use_signal(super::super::text_search::AdaptiveKeyboard::new);
    let list_id = use_signal(|| None);
    let mut typeahead_clear_task: Signal<Option<Task>> = use_signal(|| None);

    // 2. Wrap internal values into RcPartialEqValue for type-erased comparison in context
    let values = use_memo(move || {
        values_signal()
            .iter()
            .map(|v| RcPartialEqValue::new(v.clone()))
            .collect::<Vec<_>>()
    });

    // 3. Define setter that unwraps RcPartialEqValue back to T
    let set_values = use_callback(move |new_values: Vec<RcPartialEqValue>| {
        let unwrapped: Vec<T> = new_values
            .into_iter()
            .map(|v| {
                v.as_ref::<T>()
                    .unwrap_or_else(|| {
                        panic!("The values of select and all options must match types")
                    })
                    .clone()
            })
            .collect();
        set_values_internal.call(unwrapped);
    });

    let focus_state = use_focus_provider(props.roving_loop);

    // Clear typeahead on close
    use_effect(move || {
        if !open() {
            if let Some(task) = typeahead_clear_task.write().take() {
                task.cancel();
            }
            typeahead_buffer.take();
        }
    });

    let initial_focus = use_signal(|| None);

    // 4. Provide the MultiSelectContext
    use_context_provider(|| MultiSelectContext {
        typeahead_buffer,
        open,
        values,
        set_values,
        options,
        adaptive_keyboard,
        list_id,
        focus_state,
        disabled: props.disabled,
        placeholder: props.placeholder,
        initial_focus,
    });

    rsx! {
        div { "data-state": if open() { "open" } else { "closed" }, ..props.attributes, {props.children} }
    }
}