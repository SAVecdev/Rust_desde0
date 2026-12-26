use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use lista::{Cosa, Filtro, Lista};

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let lista = RwSignal::new(Lista::default());
    let filtro = RwSignal::new(Filtro::Todas);
    let faltan = Memo::new(move |_| lista.with(Lista::faltan));

    view! {
        <h1>"Lista de la compra"</h1>
        <Formulario al_anadir=move |nombre: String| lista.try_update(|l| l.anadir(&nombre)).unwrap_or(false) />
        <p id="faltan">
            {move || match faltan.get() {
                0 => "No falta nada".to_string(),
                1 => "Falta 1 cosa".to_string(),
                n => format!("Faltan {n} cosas"),
            }}
        </p>
        <div class="filtros">
            <Boton filtro cual=Filtro::Todas texto="Todas" />
            <Boton filtro cual=Filtro::Faltan texto="Faltan" />
            <Boton filtro cual=Filtro::Compradas texto="Compradas" />
        </div>
        <ul>
            <For
                each=move || lista.with(|l| l.ver(filtro.get()))
                key=|cosa| (cosa.id, cosa.comprada)
                children=move |cosa| view! { <Renglon cosa lista /> }
            />
        </ul>
    }
}

/// Un campo de texto. Lo que se hace con el resultado lo decide quien lo usa.
#[component]
fn Formulario(al_anadir: impl Fn(String) -> bool + 'static) -> impl IntoView {
    let texto = RwSignal::new(String::new());
    let enviar = move |ev: SubmitEvent| {
        ev.prevent_default(); // que el navegador no recargue la página
        if al_anadir(texto.get()) {
            texto.set(String::new());
        }
    };
    view! {
        <form on:submit=enviar>
            <input type="text" aria-label="Qué hace falta" placeholder="Pan, leche…" bind:value=texto />
            <button>"Añadir"</button>
        </form>
    }
}

#[component]
fn Boton(filtro: RwSignal<Filtro>, cual: Filtro, texto: &'static str) -> impl IntoView {
    view! {
        <button aria-pressed=move || (filtro.get() == cual).to_string() on:click=move |_| filtro.set(cual)>
            {texto}
        </button>
    }
}

#[component]
fn Renglon(cosa: Cosa, lista: RwSignal<Lista>) -> impl IntoView {
    let id = cosa.id;
    let quitar = format!("Quitar {}", cosa.nombre);
    view! {
        <li class:comprado=cosa.comprada>
            <label>
                <input type="checkbox" prop:checked=cosa.comprada on:change=move |_| lista.update(|l| l.cambiar(id)) />
                " "{cosa.nombre}
            </label>
            <button aria-label=quitar on:click=move |_| lista.update(|l| l.quitar(id))>"×"</button>
        </li>
    }
}
