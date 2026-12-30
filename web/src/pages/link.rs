//! Link a home computer by code (`/link`, from `./install.sh link`). Cloud only (B3).

use crate::actions::frame::Frame;
use crate::adapters::address::param;
use crate::adapters::me::me;
use crate::adapters::page::focus_soon;
use crate::components::login::auth_shell::{auth_shell, auth_skeleton, not_cloud_card};
use crate::components::login::whole_page::LoginPage;
use crate::locales::{fill, rich, w};
use crate::pages::link_form::LinkForm;
use crate::services::code_format::format_link_code;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PageState {
    Loading,
    NotCloud,
    NeedLogin,
    Ready,
}

#[component]
pub(crate) fn LinkPage() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(PageState::Loading);
    let email = RwSignal::new(String::new());
    let code = RwSignal::new(format_link_code(&param("code").unwrap_or_default()));
    let linked = RwSignal::new(None::<String>);

    let check_me = Callback::new(move |()| {
        spawn_local(async move {
            let next = match me().await {
                Ok(m) if m.at_home() => PageState::NotCloud,
                Ok(m) if m.logged_in() && !m.must_change_password() => {
                    if let Some(a) = m.account() {
                        email.try_set(a.email.clone());
                    }
                    frame.cloud_signed_in.set(true);
                    PageState::Ready
                }
                _ => PageState::NeedLogin,
            };
            state.try_set(next);
        });
    });
    check_me.run(());

    let on_linked = Callback::new(move |name: String| {
        linked.set(Some(name));
        focus_soon("#link-done-title");
    });

    move || {
        match state.get() {
        PageState::NeedLogin => view! { <LoginPage why=Signal::stored(None) on_done=check_me /> }.into_any(),
        PageState::Loading => auth_shell(auth_skeleton()),
        PageState::NotCloud => not_cloud_card(
            w().link.not_cloud_title,
            rich(w().link.not_cloud_detail, |k| (k == "cmd").then(|| view! { <code>"./install.sh link"</code> }.into_any())).into_any(),
        ),
        PageState::Ready => auth_shell(match linked.get() {
            Some(name) => view! {
                <p class="link-ok" role="status">"✓ " {w().link.linked_badge}</p>
                <h1 id="link-done-title" class="auth-title" tabindex="-1">{fill(w().link.linked_title, &[("home", &name)])}</h1>
                <p class="lead">{w().link.linked_detail}</p>
                <A href="/watch" attr:class="button auth-full">{w().shared.your_cameras}</A>
            }.into_any(),
            None => view! { <LinkForm code=code email=email.into() on_linked=on_linked /> }.into_any(),
        }),
    }
    }
}
