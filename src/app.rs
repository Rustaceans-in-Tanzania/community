use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, WildcardSegment,
};

use crate::components::{NavBar, HeroSection, AboutSection, CtaSection, Footer};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/rust-tz.css"/>
        <Title text="Rust Tanzania — Community"/>
        <Meta name="description" content="Tanzania's home for Rust developers. Learn, build, and collaborate with a growing community passionate about the Rust programming language."/>
        <Meta name="theme-color" content="#e8622a"/>
        <Meta property="og:title" content="Rust Tanzania — Community"/>
        <Meta property="og:description" content="Tanzania's home for Rust developers. Join our Discord, Telegram, and GitHub!"/>
        <Meta property="og:type" content="website"/>

        <Router>
            <Routes fallback=move || view! { <NotFound/> }>
                <Route path=StaticSegment("") view=HomePage/>
                <Route path=WildcardSegment("any") view=NotFound/>
            </Routes>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <NavBar/>
        <main>
            <HeroSection/>
            <AboutSection/>
            <CtaSection/>
        </main>
        <Footer/>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    {
        let resp = expect_context::<leptos_actix::ResponseOptions>();
        resp.set_status(actix_web::http::StatusCode::NOT_FOUND);
    }

    view! {
        <div class="not-found">
            <h1>"🦀 404 — Page Not Found"</h1>
            <p>"Looks like this page wandered into unsafe territory."</p>
            <a href="/" class="btn-primary">"← Back Home"</a>
        </div>
    }
}
