//! SelectList component implementation.

use crate::{
    select::context::{SelectListContext, use_any_select_context}, use_animated_open, use_effect, use_id_or, use_unique_id,
};
use dioxus::prelude::*;

use super::super::context::SelectContext;

/// The props for the [`SelectList`] component
#[derive(Props, Clone, PartialEq)]
pub struct SelectListProps {
    /// The ID of the list for ARIA attributes
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes for the list
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the list
    pub children: Element,
}

/// # SelectList
///
/// The dropdown list container for the [`Select`](super::select::Select) component that contains the
/// [`SelectOption`](super::option::SelectOption)s. The list will only be rendered when the select is open.
///
/// This must be used inside a [`Select`](super::select::Select) component.
///
/// ## Example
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
#[component]
pub fn SelectList(props: SelectListProps) -> Element {
    let mut ctx = use_any_select_context();
    let open = ctx.open();

    let id_gen = use_unique_id();
    let id = use_id_or(id_gen, props.id);
    use_effect(move || {
        ctx.list_id().set(Some(id()));
    });

    let mut listbox_ref: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);
    let focused = move || open() && !ctx.any_focused();

    use_effect(move || {
        let Some(listbox_ref) = listbox_ref() else { return };
        if focused() {
            spawn(async move {
                let _ = listbox_ref.set_focus(true).await;
            });
        }
    });

    let onkeydown = move |event: KeyboardEvent| {
        let key = event.key();
        let code = event.code();

        if let Key::Character(actual_char) = &key {
            if let Some(actual_char) = actual_char.chars().next() {
                ctx.learn_from_keyboard(code.to_string(), actual_char);
            }
        }

        let mut arrow_key_navigation = |event: KeyboardEvent| {
            ctx.typeahead_buffer().take();
            event.prevent_default();
            event.stop_propagation();
        };

        match key {
            Key::Character(new_text) => {
                if new_text == " " {
                    ctx.select_focused_item();
                    event.prevent_default();
                    event.stop_propagation();
                    return;
                }
                ctx.add_to_typeahead(&new_text);
            }
            Key::ArrowUp => {
                arrow_key_navigation(event);
                ctx.focus_prev();
            }
            Key::End => {
                arrow_key_navigation(event);
                ctx.focus_last();
            }
            Key::ArrowDown => {
                arrow_key_navigation(event);
                ctx.focus_next();
            }
            Key::Home => {
                arrow_key_navigation(event);
                ctx.focus_first();
            }
            Key::Enter => {
                ctx.select_focused_item();
                event.prevent_default();
                event.stop_propagation();
            }
            Key::Escape => {
                ctx.set_open(false);
                event.prevent_default();
                event.stop_propagation();
            }
            _ => {}
        }
    };

    let render = open;

    use_context_provider(|| SelectListContext {
        render: render.into(),
    });

    rsx! {
        if render() {
            div {
                id,
                role: "listbox",
                tabindex: if focused() { "0" } else { "-1" },

                // Data attributes
                "data-state": if open() { "open" } else { "closed" },

                onmounted: move |evt| listbox_ref.set(Some(evt.data())),
                onkeydown,
                onblur: move |_| {
                    if focused() {
                        ctx.set_open(false);
                    }
                },
                ..props.attributes,
                {props.children}
            }
        } else {
            // If not rendering, return children directly so we can populate the selected list, but they should choose to not render themselves
            {props.children}
        }
    }
}