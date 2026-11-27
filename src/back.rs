use crate::Screen;
use leptos::prelude::*;
use web_sys::MouseEvent;

#[component]
pub fn button(set_screen: WriteSignal<Screen>) -> impl IntoView {
    let on_click = move |_ev: MouseEvent| {
        set_screen(Screen::MainMenu);
    };
    view! {
        <button class="back" on:click=on_click>
            Back to main
        </button>
    }
}
