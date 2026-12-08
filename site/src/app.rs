//! The page: the header, the search box (its words kept in the URL's
//! `?q=`, so a search can be shared), a card per matching idiom, and
//! the footer as the other X_eTaL live demos show it.

use finder_site::{as_recorded, catalog, matches, run, type_of, Idiom, Outcome};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;

const REPO: &str = "https://github.com/softwarewrighter/X_eTaL-idiom-finder";
const XETAL: &str = "https://github.com/softwarewrighter/X_eTaL";
const PLAYGROUND: &str = "https://softwarewrighter.github.io/X_eTaL/";

thread_local! {
    /// Runs by program text: a card filtered out and back in, or a
    /// program edited back, is not run again.
    static RUNS: RefCell<HashMap<String, (Outcome, Option<String>)>> = RefCell::new(HashMap::new());
}

fn run_cached(src: &str) -> (Outcome, Option<String>) {
    if let Some(r) = RUNS.with(|m| m.borrow().get(src).cloned()) {
        return r;
    }
    let r = (run(src), type_of(src));
    RUNS.with(|m| m.borrow_mut().insert(src.to_string(), r.clone()));
    r
}

/// The `q` of the page's URL.
fn query_from_url() -> String {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .and_then(|s| web_sys::UrlSearchParams::new_with_str(&s).ok())
        .and_then(|p| p.get("q"))
        .unwrap_or_default()
}

/// Keep the search in the URL (replacing, not adding, a history entry).
fn query_to_url(q: &str) {
    let Some(w) = web_sys::window() else { return };
    let path = w.location().pathname().unwrap_or_default();
    let url = match q.trim() {
        "" => path,
        t => {
            let p = web_sys::UrlSearchParams::new().ok();
            match p {
                Some(p) => {
                    p.set("q", t);
                    format!("{path}?{}", String::from(p.to_string()))
                }
                None => path,
            }
        }
    };
    if let Ok(h) = w.history() {
        let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
    }
}

fn sep() -> Html {
    html! { <span class="sep">{ "\u{00b7}" }</span> }
}

fn footer() -> Html {
    html! {
        <footer>
            <span>{ "Copyright (c) 2026 Michael A Wright" }</span>{ sep() }
            <span>{ "MIT License" }</span>{ sep() }
            <a href={REPO} target="_blank">{ "Repository" }</a>{ sep() }
            <a href={format!("{REPO}/blob/main/catalog/idioms.xtln")} target="_blank">{ "The catalog" }</a>{ sep() }
            <span>{ format!("X_eTaL {}", env!("XETAL_SHA")) }</span>{ sep() }
            <span>{ format!("X_eTaL-libraries {}", env!("LIBRARIES_SHA")) }</span>{ sep() }
            <span>{ format!("build (host {}, sha {}, {})", env!("BUILD_HOST"), env!("BUILD_SHA"), env!("BUILD_TIMESTAMP")) }</span>
        </footer>
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let idioms = use_memo((), |_| match catalog() {
        Ok(v) => Ok(v.into_iter().map(Rc::new).collect::<Vec<_>>()),
        Err(e) => Err(e),
    });
    let query = use_state(query_from_url);
    let oninput = {
        let query = query.clone();
        Callback::from(move |e: InputEvent| {
            let v = e.target_unchecked_into::<HtmlInputElement>().value();
            query_to_url(&v);
            query.set(v);
        })
    };
    let body = match idioms.as_ref() {
        Err(e) => html! { <p class="error">{ e }</p> },
        Ok(all) => {
            let hits: Vec<&Rc<Idiom>> = all.iter().filter(|i| matches(i, &query)).collect();
            let verified = all.iter().filter(|i| i.verified()).count();
            html! {
                <>
                <p class="lede">
                    { format!("{} idioms in ", all.len()) }<a href={XETAL} target="_blank">{ "X_eTaL" }</a>
                    { format!(", the typed array language, beside APL, J, BQN, K, Uiua, Haskell, Rust and Python. \
                       The {verified} verified ones run here, in your browser, by the pinned X_eTaL (WebAssembly): \
                       edit one and run it again. Search by name, tag, or a phrase you know from another language. ") }
                    <a href={PLAYGROUND} target="_blank">{ "The X_eTaL playground" }</a>{ "." }
                </p>
                <input id="q" type="search" value={(*query).clone()} {oninput} autofocus=true
                    aria-label="Search idioms" placeholder="Search: sum, scan, foldl, iter().map, +/, leetcode ..." />
                <div id="count">{ format!("{} of {} idioms", hits.len(), all.len()) }</div>
                <main id="cards">
                    { for hits.into_iter().map(|i| html! { <Card key={i.id.clone()} idiom={i.clone()} /> }) }
                </main>
                </>
            }
        }
    };
    html! {
        <>
        <header><h1><a href="./">{ "X_eTaL idiom finder" }</a></h1></header>
        <div class="page">{ body }</div>
        { footer() }
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub idiom: Rc<Idiom>,
}

fn lines(s: &str) -> u32 {
    s.lines().count().max(1) as u32
}

#[function_component(Card)]
pub fn card(props: &CardProps) -> Html {
    let i = &props.idiom;
    let e = &i.entry;
    let original = i.program();
    let text = use_state(|| original.clone());
    // A verified idiom runs at once; one shown (it reads or writes
    // files or the terminal) runs when asked.
    let result = use_state(|| i.verified().then(|| run_cached(&original)));
    let on_edit = {
        let text = text.clone();
        Callback::from(move |ev: InputEvent| text.set(ev.target_unchecked_into::<HtmlTextAreaElement>().value()))
    };
    let do_run = {
        let (text, result) = (text.clone(), result.clone());
        Callback::from(move |_: ()| result.set(Some(run_cached(&text))))
    };
    let on_run = do_run.reform(|_: MouseEvent| ());
    let on_key = {
        let do_run = do_run.clone();
        Callback::from(move |k: KeyboardEvent| {
            if k.key() == "Enter" && (k.ctrl_key() || k.meta_key()) {
                k.prevent_default();
                do_run.emit(());
            }
        })
    };
    let on_reset = {
        let (text, result, original, verified) = (text.clone(), result.clone(), original.clone(), i.verified());
        Callback::from(move |_: MouseEvent| {
            text.set(original.clone());
            result.set(verified.then(|| run_cached(&original)));
        })
    };
    let edited = *text != original;
    let outcome = match result.as_ref() {
        None => html! {},
        Some((Outcome::Printed(out), ty)) => {
            let check = match (&e.output, edited) {
                (Some(rec), false) if as_recorded(out, rec) => html! { <span class="ok">{ "\u{2713} as recorded" }</span> },
                (Some(rec), false) => html! { <span class="bad">{ format!("recorded: {rec}") }</span> },
                _ => html! {},
            };
            html! {
                <>
                <pre class="out" aria-label="Output">{ if out.is_empty() { "(nothing printed)" } else { out } }</pre>
                <div class="meta">
                    { "Run in your browser" }
                    { for ty.as_ref().map(|t| html! { <>{ sep() }{ format!("type {t}") }</> }) }
                    { sep() }{ check }
                </div>
                </>
            }
        }
        Some((Outcome::Failed(err), _)) => html! { <pre class="out err">{ err }</pre> },
    };
    let has_program = !original.is_empty();
    html! {
        <article class="card" id={i.id.clone()}>
            <h2><a href={format!("#{}", i.id)}>{ &e.name }</a><span class={classes!("st", e.status.clone())}>{ &e.status }</span></h2>
            <div class="sum">{ &e.summary }</div>
            if has_program {
                <textarea class="src" spellcheck="false" rows={lines(&text).to_string()} value={(*text).clone()}
                    oninput={on_edit} onkeydown={on_key} aria-label={format!("{} in X_eTaL", e.name)} />
                <div class="buttons">
                    <button onclick={on_run} title="Run (Ctrl or Cmd + Enter)">{ "Run" }</button>
                    if edited { <button class="quiet" onclick={on_reset}>{ "Reset" }</button> }
                    if !i.verified() { <span class="meta">{ "Runs when asked: it reads or writes outside the page" }</span> }
                </div>
            }
            { outcome }
            if let Some(r) = &e.reason { <div class="reason">{ r }</div> }
            <div class="meta">{ &e.category }{ sep() }{ &e.kind }{ sep() }{ &i.id }</div>
            if !i.counterparts.is_empty() {
                <details>
                    <summary>{ format!("In other languages ({})", i.counterparts.len()) }</summary>
                    <table>
                        { for i.counterparts.iter().map(|(l, c)| html! { <tr><td>{ l }</td><td><code>{ c }</code></td></tr> }) }
                    </table>
                </details>
            }
            <details><summary>{ "Source" }</summary><p class="source">{ &e.source }</p></details>
        </article>
    }
}
