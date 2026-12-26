//! Focused "+ Add camera" modal: live single-use QR pairing with 5:00 countdown, expiry overlay,
//! 3-second handshake detection, and "Use this device as a camera" secondary path (R1-Q3).

use std::collections::HashSet;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use serde::Deserialize;

use super::place::PlaceQuestions;
use super::wifi::AddWifi;
use super::{Ctx, HomeCtx, focus_soon, visible};
use crate::util;

#[derive(Deserialize, Clone, Debug)]
struct QrPair {
    #[serde(default)]
    expires_at: u64,
    qr_size: usize,
    qr_rows: Vec<String>,
}

/// The code's dark squares, as one path.
fn qr_path(rows: &[String]) -> String {
    use std::fmt::Write as _;
    let mut d = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'1' {
                let _ = write!(d, "M{x},{y}h1v1h-1z");
            }
        }
    }
    d
}

#[derive(Clone, Debug)]
enum QrState {
    Loading,
    Active(QrPair),
    Expired(QrPair),
    Paired { id: String, name: String },
    Error { msg: String, forbidden: bool },
}

fn now_secs() -> u64 {
    (util::now_ms() / 1000).max(0) as u64
}

fn fmt_countdown(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// Centered modal for pairing a spare phone (Cloud QR or LAN Wi-Fi instructions) or using this
/// device as a camera. Calls `on_close(Some(new_cam_id))` when closed after a successful pair.
#[component]
#[allow(clippy::too_many_lines, clippy::needless_pass_by_value, reason = "Leptos modal component with live QR state machine")]
pub(super) fn AddCameraModal(site_id: String, site_name: String, on_close: Callback<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let is_lan = ctx.lan.get_untracked();
    let site_id_sv = StoredValue::new(site_id.clone());

    let snapshot = move || -> HashSet<String> {
        let sid = site_id_sv.get_value();
        ctx.sites.with_untracked(|v| v.iter().find(|s| s.id == sid).map_or_default(|s| s.cameras.iter().map(|c| c.id.clone()).collect()))
    };
    let initial_ids = StoredValue::new(snapshot());
    let state = RwSignal::new(QrState::Loading);
    let refreshing = RwSignal::new(false);
    let refresh_err = RwSignal::new(Option::<String>::None);
    let tick_secs = RwSignal::new(now_secs());

    let fetch_qr = Callback::new(move |is_refresh: bool| {
        if refreshing.get_untracked() {
            return;
        }
        refreshing.set(true);
        refresh_err.set(None);
        if !is_refresh {
            state.set(QrState::Loading);
        }
        let sid = site_id_sv.get_value();
        spawn_local(async move {
            match util::fetch_method("POST", &format!("/api/homes/{sid}/pair"), None).await {
                Ok((200, body)) => match serde_json::from_str::<QrPair>(&body) {
                    Ok(mut q) => {
                        if q.expires_at == 0 {
                            q.expires_at = now_secs().saturating_add(300);
                        }
                        tick_secs.try_set(now_secs());
                        state.try_set(QrState::Active(q));
                    }
                    Err(e) => {
                        if is_refresh {
                            refresh_err.try_set(Some(format!("Couldn't create QR code: {e}.")));
                        } else {
                            state.try_set(QrState::Error { msg: e.to_string(), forbidden: false });
                        }
                    }
                },
                Ok((403, why)) => {
                    state.try_set(QrState::Error { msg: why.trim().to_string(), forbidden: true });
                }
                Ok((_, why)) => {
                    let m = why.trim().to_string();
                    if is_refresh {
                        refresh_err.try_set(Some(format!("Couldn't create QR code: {m}.")));
                    } else {
                        state.try_set(QrState::Error { msg: m, forbidden: false });
                    }
                }
                Err(e) => {
                    if is_refresh {
                        refresh_err.try_set(Some(format!("Couldn't create QR code: {e}.")));
                    } else {
                        state.try_set(QrState::Error { msg: e, forbidden: false });
                    }
                }
            }
            refreshing.try_set(false);
        });
    });

    // Focus the close button on mount and immediately request a QR on Cloud
    focus_soon("#add-cam-close");
    if !is_lan {
        fetch_qr.run(false);
    }

    // 1 Hz countdown ticker + automatic transition to Expired at 0:00
    let sec_timer = (!is_lan).then(|| {
        util::Interval::new(1_000, move || {
            let now = now_secs();
            tick_secs.try_set(now);
            if let Some(QrState::Active(q)) = state.try_get_untracked()
                && now >= q.expires_at
            {
                state.try_set(QrState::Expired(q));
                focus_soon("#qr-refresh");
            }
        })
    });
    let sec_timer = StoredValue::new_local(sec_timer);

    // 3 s fast polling while QR is active and tab is visible
    let poll_timer = (!is_lan).then(|| {
        util::Interval::new(3_000, move || {
            if !visible() {
                return;
            }
            if matches!(state.try_get_untracked(), Some(QrState::Active(_))) {
                ctx.refresh();
            }
        })
    });
    let poll_timer = StoredValue::new_local(poll_timer);

    on_cleanup(move || {
        sec_timer.set_value(None);
        poll_timer.set_value(None);
    });

    // Detect newly paired camera appearing in ctx.sites
    Effect::new(move |_| {
        if is_lan {
            return;
        }
        let sid = site_id_sv.get_value();
        let found_new = ctx
            .sites
            .with(|v| v.iter().find(|s| s.id == sid).and_then(|s| initial_ids.with_value(|old| s.cameras.iter().find(|c| !old.contains(&c.id) && !c.pending).map(|c| (c.id.clone(), c.name.clone())))));
        if let Some((id, name)) = found_new
            && matches!(state.get_untracked(), QrState::Active(_) | QrState::Expired(_))
        {
            ctx.frame.say(format!("{name} paired."), false);
            state.set(QrState::Paired { id, name });
            // what the server asks about it comes with the homes, read beside this list
            ctx.refresh();
            focus_soon("#qr-done");
        }
    });

    let close_plain = move || on_close.run(None);
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            close_plain();
        }
    };
    let several = ctx.sites.with_untracked(|v| v.len() > 1);
    let home = HomeCtx::follow(ctx, site_id.clone());
    let wifi = RwSignal::new(false);
    let cam_href = if is_lan { "/camera".to_string() } else { format!("/camera?site={site_id}") };

    view! {
        <div class="modal-backdrop" on:click=move |_| close_plain() on:keydown=keys>
            <div class="modal add-cam-modal" role="dialog" aria-modal="true" aria-labelledby="add-cam-title" on:click=|e| e.stop_propagation()>
                <div class="modal-head">
                    <h2 id="add-cam-title">{if several { format!("Add a camera to {site_name}") } else { "Add a camera".into() }}</h2>
                    <button type="button" id="add-cam-close" class="quiet" on:click=move |_| close_plain()>"Close"</button>
                </div>
                <div class="modal-body">
                    {if is_lan {
                        view! {
                            <Show when=move || wifi.get() fallback=move || {
                                let href = cam_href.clone();
                                view! {
                                    <p>"Open this page on your spare phone while connected to the same home Wi-Fi, then choose “Use this device as a camera”."</p>
                                    <div class="actions">
                                        <a class="button wide" href=href on:click=move |_| close_plain()>"Use this device as a camera"</a>
                                    </div>
                                    <hr class="modal-divider" />
                                    <div class="modal-alt">
                                        <p class="hint">"Have a Wi-Fi camera, or a recorder with cameras?"</p>
                                        <button type="button" class="secondary" on:click=move |_| { wifi.set(true); focus_soon("#wifi-title"); }>"Add a Wi-Fi camera"</button>
                                    </div>
                                }
                            }>
                                <AddWifi on_close=on_close on_back=Callback::new(move |()| wifi.set(false)) />
                            </Show>
                        }.into_any()
                    } else {
                        view! {
                            {move || match state.get() {
                                QrState::Loading => view! {
                                    <ol class="pair-steps">
                                        <li>"Open Old Phone Home Cam on your spare Android phone and tap “Scan QR code”."</li>
                                        <li>"Point it at this code:"</li>
                                    </ol>
                                    <div class="qr-stage">
                                        <div class="qr-card"><div class="sk qr-sk" aria-hidden="true"></div></div>
                                        <p class="hint">"Creating pairing code…"</p>
                                    </div>
                                }.into_any(),
                                QrState::Active(q) => {
                                    let size = q.qr_size;
                                    let vb = format!("-4 -4 {} {}", size + 8, size + 8);
                                    let path = qr_path(&q.qr_rows);
                                    let exp = q.expires_at;
                                    view! {
                                        <ol class="pair-steps">
                                            <li>"Open Old Phone Home Cam on your spare Android phone and tap “Scan QR code”."</li>
                                            <li>"Point it at this code:"</li>
                                        </ol>
                                        <div class="qr-stage">
                                            <div class="qr-card">
                                                <svg class="qr-svg" viewBox=vb role="img" aria-label="Phone pairing QR code">
                                                    <rect x="-4" y="-4" width=size + 8 height=size + 8 fill="#ffffff" />
                                                    <path d=path fill="#000000" />
                                                </svg>
                                            </div>
                                            <p class="hint qr-countdown">
                                                {move || format!("Valid for {} · Single-use", fmt_countdown(exp.saturating_sub(tick_secs.get())))}
                                            </p>
                                            {move || refresh_err.get().map(|e| view! { <p class="field-error" role="alert">"⚠ " {e}</p> })}
                                            <div class="actions">
                                                <button type="button" id="qr-refresh" class="secondary" disabled=move || refreshing.get()
                                                    aria-busy=move || refreshing.get().to_string() on:click=move |_| fetch_qr.run(true)>
                                                    {move || if refreshing.get() { "Generating…" } else { "Generate new QR" }}
                                                </button>
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                                QrState::Expired(q) => {
                                    let size = q.qr_size;
                                    let vb = format!("-4 -4 {} {}", size + 8, size + 8);
                                    let path = qr_path(&q.qr_rows);
                                    view! {
                                        <div class="qr-stage">
                                            <div class="qr-card expired">
                                                <svg class="qr-svg dimmed" viewBox=vb aria-hidden="true">
                                                    <rect x="-4" y="-4" width=size + 8 height=size + 8 fill="#ffffff" />
                                                    <path d=path fill="#000000" />
                                                </svg>
                                                <div class="qr-overlay">
                                                    <p>"This code has expired."</p>
                                                    <button type="button" id="qr-refresh" disabled=move || refreshing.get()
                                                        aria-busy=move || refreshing.get().to_string() on:click=move |_| fetch_qr.run(true)>
                                                        {move || if refreshing.get() { "Generating…" } else { "Generate new QR" }}
                                                    </button>
                                                </div>
                                            </div>
                                            {move || refresh_err.get().map(|e| view! { <p class="field-error" role="alert">"⚠ " {e}</p> })}
                                        </div>
                                    }.into_any()
                                }
                                QrState::Paired { id, name } => {
                                    let paired = id.clone();
                                    view! {
                                        <div class="qr-paired" role="status">
                                            <p class="paired-head"><i class="dot ok" aria-hidden="true"></i>"✓ " {name} " paired"</p>
                                            <p class="hint">"It's listed now, and its first picture comes in a moment."</p>
                                            <PlaceQuestions home=home only=paired />
                                            <div class="actions">
                                                <button type="button" id="qr-done" on:click=move |_| on_close.run(Some(id.clone()))>"Done"</button>
                                                <button type="button" class="secondary" on:click=move |_| {
                                                    initial_ids.set_value(snapshot());
                                                    fetch_qr.run(false);
                                                }>"Pair another phone"</button>
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                                QrState::Error { msg, forbidden } => view! {
                                    <div class="qr-stage">
                                        <p class="field-error" role="alert">"⚠ Couldn't create QR code: " {msg} "."</p>
                                        <div class="actions">
                                            {if forbidden {
                                                // not said in the Android app (`util::in_app`)
                                                (!util::in_app()).then(|| view! { <A href="/settings" attr:class="button" on:click=move |_| close_plain()>"Upgrade plan"</A> }).into_any()
                                            } else {
                                                view! {
                                                    <button type="button" id="qr-refresh" disabled=move || refreshing.get()
                                                        on:click=move |_| fetch_qr.run(false)>"Try again"</button>
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>
                                }.into_any(),
                            }}
                            <hr class="modal-divider" />
                            <div class="modal-alt">
                                <p class="hint">"Want to record with this device instead?"</p>
                                <a class="button secondary" href=cam_href on:click=move |_| close_plain()>"Use this device as a camera"</a>
                            </div>
                        }.into_any()
                    }}
                </div>
            </div>
        </div>
    }
}
