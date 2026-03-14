use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);

    view! {
        <nav class="navbar">
            <div class="container navbar-inner">
                // Logo
                <a href="/" class="navbar-logo">
                    <span class="logo-crab">"🦀"</span>
                    <span class="logo-text">
                        <span class="gradient-text">"Rust"</span>
                        " Tanzania"
                    </span>
                </a>

                // Desktop Nav links
                <ul class="navbar-links">
                    <li><a href="#about" class="nav-link">"About"</a></li>
                    <li><a href="#community" class="nav-link">"Community"</a></li>
                    <li><a href="#events" class="nav-link">"Events"</a></li>
                    <li>
                        <a href="https://github.com/rustz" target="_blank" class="nav-link nav-link-icon">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor">
                                <path d="M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z"/>
                            </svg>
                            "GitHub"
                        </a>
                    </li>
                </ul>

                // CTA
                <div class="navbar-cta">
                    <a href="https://discord.gg/rustz" target="_blank" class="btn-primary">
                        "Join Discord"
                    </a>
                </div>

                // Mobile hamburger
                <button
                    class="hamburger"
                    on:click=move |_| set_menu_open.update(|v| *v = !*v)
                    aria-label="Toggle menu"
                >
                    <span class:open=move || menu_open.get()></span>
                    <span class:open=move || menu_open.get()></span>
                    <span class:open=move || menu_open.get()></span>
                </button>
            </div>

            // Mobile menu
            <div class="mobile-menu" class:is-open=move || menu_open.get()>
                <a href="#about" class="mobile-nav-link" on:click=move |_| set_menu_open.set(false)>"About"</a>
                <a href="#community" class="mobile-nav-link" on:click=move |_| set_menu_open.set(false)>"Community"</a>
                <a href="#events" class="mobile-nav-link" on:click=move |_| set_menu_open.set(false)>"Events"</a>
                <a href="https://github.com/rustz" target="_blank" class="mobile-nav-link">"GitHub"</a>
                <a href="https://discord.gg/rustz" target="_blank" class="btn-primary mobile-cta">"Join Discord"</a>
            </div>
        </nav>
    }
}
