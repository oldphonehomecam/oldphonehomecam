//! Watching: on the home network straight from the agent (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! Cameras with their latest still, a day's periods with pictures, playback, live view.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Camera, Query, SiteInfo};

mod cam;
mod health;
mod settings;
mod time;

use crate::client::Client;
use crate::net::Link;
use crate::util::{self, Res};

use self::cam::{CamCard, CamView};
use self::health::HealthPanel;
use self::settings::{Pending, Storage};

pub(super) fn blob_url(bytes: &[u8], mime: &str) -> Option<String> {
    let arr = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let o = web_sys::BlobPropertyBag::new();
    o.set_type(mime);
    let b = web_sys::Blob::new_with_u8_array_sequence_and_options(&arr, &o).ok()?;
    web_sys::Url::create_object_url_with_blob(&b).ok()
}

/// The page's session with its store (none until connected).
pub(super) type ClientSig = RwSignal<Option<Rc<Client>>, LocalStorage>;

/// Pictures by hash, as object URLs.
#[derive(Clone, Copy)]
pub(super) struct Pics(StoredValue<HashMap<String, String>, LocalStorage>);

impl Pics {
    fn new() -> Self {
        Self(StoredValue::new_local(HashMap::new()))
    }

    async fn url(self, c: &Client, hash: &str) -> Option<String> {
        if let Some(u) = self.0.with_value(|m| m.get(hash).cloned()) {
            return Some(u);
        }
        let b = c.fetch(hash).await.ok()?;
        let u = blob_url(&b, "image/jpeg")?;
        self.0.update_value(|m| {
            m.insert(hash.into(), u.clone());
        });
        Some(u)
    }
}

/// Connect to whoever serves this page: the home's agent (no login to watch), or the server (the
/// owner's login).
async fn connect() -> Res<(Rc<Client>, String)> {
    let me: serde_json::Value = serde_json::from_str(&util::fetch_text("/api/me", None).await?).map_err(|e| e.to_string())?;
    // a page served by the agent itself (LAN, no server): its socket, no login needed to watch
    let lan = me["lan"].as_bool().unwrap_or(false);
    if !lan && !me["owner"].as_bool().unwrap_or(false) {
        return Err("login".into());
    }
    let (link, inc) = Link::server().await?;
    let mode = if lan { "on the home network (from the agent)" } else { "through the server" };
    Ok((Client::start(link, inc, "").await?, mode.into()))
}

#[component]
pub fn Watch() -> impl IntoView {
    let client = RwSignal::new_local(None::<Rc<Client>>);
    let (mode, set_mode) = signal(String::new());
    let (error, set_error) = signal(String::new());
    let (need_login, set_need_login) = signal(false);
    let (owner, set_owner) = signal(false);
    let sites = RwSignal::new(Vec::<SiteInfo>::new());
    let selected = RwSignal::new(None::<(SiteInfo, Camera)>);
    let pics = Pics::new();

    let refresh = Callback::new(move |(): ()| {
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.query::<Vec<SiteInfo>>(Query::Sites).await {
                Ok(mut list) => {
                    for s in &mut list {
                        s.cameras.sort_by_key(|c| (!c.online, c.name.to_lowercase()));
                    }
                    sites.set(list);
                }
                Err(e) => set_error.set(e),
            }
        });
    });
    let conn = Connection { client, set_mode, set_error, set_need_login, set_owner, refresh, generation: StoredValue::new(0) };
    conn.start();

    // a camera opens as its own screen: the phone's back gesture (and the browser's back
    // button) returns to the list
    let open = Callback::new(move |pick: (SiteInfo, Camera)| {
        let _ = util::window().history().and_then(|h| h.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("#camera")));
        selected.set(Some(pick));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let back = Callback::new(move |(): ()| {
        let _ = util::window().history().and_then(|h| h.back());
    });
    let popped = window_event_listener(leptos::ev::popstate, move |_| selected.set(None));
    on_cleanup(move || popped.remove());

    view! {
        <h1>"Watch"</h1>
        <p class="note">{move || mode.get()} " " <span class="error">{move || error.get()}</span></p>
        <div style:display=move || if selected.get().is_some() { "none" } else { "" }>
        <Show when=move || need_login.get()>
            <Login on_done=Callback::new(move |()| conn.start()) lan=false client=client />
        </Show>
        <Show when=move || client.get().is_some_and(|c| c.is_lan()) && !owner.get()>
            <details class="owner"><summary>"Owner"</summary>
                <Login on_done=Callback::new(move |()| set_owner.set(true)) lan=true client=client />
            </details>
        </Show>
        <For each=move || sites.get() key=|s| (s.id.clone(), s.cameras.iter().fold(String::new(), |mut k, c| {
            let _ = write!(k, "{}{}{}{:?}", c.id, c.online, c.pending, c.settings.keep);
            k
        }), format!("{:?}", s.keep)) let:site>
            <Home site=site client=client pics=pics owner=owner refresh=refresh open=open />
        </For>
        </div>
        {move || selected.get().map(|(site, cam)| {
            let removed = Callback::new(move |(): ()| {
                back.run(());
                refresh.run(());
            });
            view! { <CamView site=site cam=cam client=client pics=pics owner=owner removed=removed back=back /> }
        })}
    }
}

/// One home in the list: its health, what the owner looks after, and its cameras.
#[component]
fn Home(site: SiteInfo, client: ClientSig, pics: Pics, owner: ReadSignal<bool>, refresh: Callback<()>, open: Callback<(SiteInfo, Camera)>) -> impl IntoView {
    let none = site.cameras.iter().all(|c| c.pending);
    view! {
        <section>
            <h2>{site.name.clone()}</h2>
            <HealthPanel site=site.id.clone() tz=site.tz.clone() client=client />
            {let s = site.clone(); move || owner.get().then(|| view! { <Pending site=s.clone() client=client refresh=refresh /> })}
            {let s = site.clone(); move || owner.get().then(|| view! { <Storage site=s.clone() client=client refresh=refresh /> })}
            <div class="cams">
                {site.cameras.iter().filter(|c| !c.pending).map(|cam| {
                    let (s, cam) = (site.clone(), cam.clone());
                    view! { <CamCard site=s cam=cam client=client pics=pics open=open /> }
                }).collect_view()}
            </div>
            <Show when=move || none>
                <p class="note">"No cameras yet: open this app on a phone or laptop at home and choose \"Use this device as a camera\"."</p>
            </Show>
        </section>
    }
}

/// The page's connection to its store, kept up: connect, follow the cameras, reconnect.
#[derive(Clone, Copy)]
struct Connection {
    client: ClientSig,
    set_mode: WriteSignal<String>,
    set_error: WriteSignal<String>,
    set_need_login: WriteSignal<bool>,
    set_owner: WriteSignal<bool>,
    /// reads the homes and cameras again
    refresh: Callback<()>,
    /// a newer connection loop ends an older one (and leaving the page ends both)
    generation: StoredValue<u32>,
}

impl Connection {
    fn start(self) {
        self.generation.update_value(|g| *g += 1);
        spawn_local(self.run(self.generation.get_value()));
    }

    async fn run(self, mine: u32) {
        let current = move || self.generation.try_get_value() == Some(mine);
        let (set_error, set_need_login) = (self.set_error, self.set_need_login);
        set_error.set("connecting…".into());
        let (mut backoff, mut had_lan) = (2_000, false);
        while current() {
            match connect().await {
                Ok((c, m)) => {
                    backoff = 2_000;
                    had_lan |= c.is_lan();
                    self.set_owner.set(is_owner(&c).await);
                    self.set_mode.set(m);
                    set_error.set(String::new());
                    set_need_login.set(false);
                    self.client.set(Some(c.clone()));
                    self.refresh.run(());
                    // cameras come and go: the list follows
                    let mut n = 0;
                    while current() && !c.closed.get() {
                        util::sleep(1_000).await;
                        n += 1;
                        if n % 20 == 0 {
                            self.refresh.run(());
                        }
                    }
                    if current() {
                        self.set_mode.set(String::new());
                        set_error.set("connection lost: reconnecting…".into());
                    }
                }
                // the home's agent is gone for now: keep trying it often (where the server
                // answers, the owner can also log in to watch through it)
                Err(e) if had_lan => {
                    set_error.set("the home's agent is not answering: trying again".into());
                    set_need_login.set(e == "login");
                    util::sleep(backoff).await;
                    backoff = (backoff * 2).min(10_000);
                }
                Err(e) if e == "login" => {
                    set_error.set(String::new());
                    set_need_login.set(true);
                    return;
                }
                Err(e) => {
                    set_error.set(format!("{e} (trying again)"));
                    util::sleep(backoff).await;
                    backoff = (backoff * 2).min(30_000);
                }
            }
        }
    }
}

/// Is this session the owner's? Through the server, its login; on the agent's page, the owner
/// session this browser kept (forgotten once it no longer works).
async fn is_owner(c: &Client) -> bool {
    if matches!(&*c.welcome.borrow(), Some(proto::Msg::Welcome { owner: true, .. })) {
        return true;
    }
    if !c.is_lan() {
        return false;
    }
    let Some(token) = util::local_get(&lan_session_key(c)).filter(|t| !t.is_empty()) else { return false };
    let ok = c.act(Action::Resume { token }).await.is_ok();
    if !ok {
        util::local_set(&lan_session_key(c), "");
    }
    ok
}

#[component]
fn Login(on_done: Callback<()>, lan: bool, client: ClientSig) -> impl IntoView {
    let (pw, set_pw) = signal(String::new());
    let (code, set_code) = signal(String::new());
    let (err, set_err) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let r = if lan {
                match client.get_untracked() {
                    Some(c) => c.act_for(Action::Login { password: pw.get_untracked() }).await.map(|token| {
                        if let Some(t) = token.as_str() {
                            util::local_set(&lan_session_key(&c), t);
                        }
                    }),
                    None => Err("not connected".into()),
                }
            } else {
                let body = serde_json::json!({ "password": pw.get_untracked(), "code": code.get_untracked() }).to_string();
                util::fetch_text("/api/login", Some(&body)).await.map(|_| ())
            };
            match r {
                Ok(()) => {
                    set_err.set(String::new());
                    on_done.run(());
                }
                Err(e) => set_err.set(e),
            }
        });
    };
    view! {
        <form class="login" on:submit=submit>
            <input type="password" placeholder="owner password" prop:value=pw on:input=move |e| set_pw.set(event_target_value(&e)) />
            <Show when=move || !lan>
                <input inputmode="numeric" placeholder="code (if 2FA is on)" prop:value=code on:input=move |e| set_code.set(event_target_value(&e)) />
            </Show>
            <button type="submit">"Log in"</button>
            <span class="error">{err}</span>
        </form>
    }
}

/// Where this browser keeps its owner session with a home's agent.
fn lan_session_key(c: &Client) -> String {
    format!("hc_owner:{}", c.site())
}
