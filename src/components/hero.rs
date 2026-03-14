use leptos::prelude::*;

#[component]
pub fn HeroSection() -> impl IntoView {
    view! {
        <section class="hero" id="home">
            // Ambient orbs
            <div class="hero-orb hero-orb-1"></div>
            <div class="hero-orb hero-orb-2"></div>
            <div class="hero-orb hero-orb-3"></div>

            <div class="container hero-inner">
                <div class="hero-content">
                    <div class="animate-fade-in-up delay-1">
                        <span class="section-label">"🦀 Est. 2024 · Dar es Salaam"</span>
                    </div>

                    <h1 class="hero-title animate-fade-in-up delay-2">
                        "Building the "
                        <span class="gradient-text">"Rust"</span>
                        " Community"
                        <br/>
                        "in "
                        <span class="gradient-text-subtle">"Tanzania"</span>
                    </h1>

                    <p class="hero-subtitle animate-fade-in-up delay-3">
                        "Join a growing community of developers passionate about Rust — "
                        "the systems programming language built for speed, safety, and reliability. "
                        "Let's learn, build, and grow together."
                    </p>

                    <div class="hero-actions animate-fade-in-up delay-4">
                        <a href="https://discord.gg/rustz" target="_blank" class="btn-primary hero-btn">
                            <span>"💬"</span>" Join Discord"
                        </a>
                        <a href="#about" class="btn-outline hero-btn">
                            "Learn More →"
                        </a>
                    </div>

                    <div class="hero-stats animate-fade-in-up delay-5">
                        <div class="stat-item">
                            <span class="stat-number gradient-text">"200+"</span>
                            <span class="stat-label">"Members"</span>
                        </div>
                        <div class="stat-divider"></div>
                        <div class="stat-item">
                            <span class="stat-number gradient-text">"15+"</span>
                            <span class="stat-label">"Events Held"</span>
                        </div>
                        <div class="stat-divider"></div>
                        <div class="stat-item">
                            <span class="stat-number gradient-text">"Open"</span>
                            <span class="stat-label">"Source First"</span>
                        </div>
                    </div>
                </div>

                // Hero image / Ferris mascot
                <div class="hero-visual animate-fade-in-up delay-3">
                    <div class="hero-image-wrapper animate-float">
                        <img src="/assets/hero.png" alt="Rust Tanzania community mascot" class="hero-image"/>
                        <div class="hero-image-glow"></div>
                    </div>

                    // Floating badges
                    <div class="badge badge-top-right animate-fade-in-up delay-5">
                        <span class="badge-icon">"⚡"</span>
                        <div>
                            <div class="badge-title">"Zero Cost"</div>
                            <div class="badge-sub">"Abstractions"</div>
                        </div>
                    </div>

                    <div class="badge badge-bottom-left animate-fade-in-up delay-6">
                        <span class="badge-icon">"🔐"</span>
                        <div>
                            <div class="badge-title">"Memory Safe"</div>
                            <div class="badge-sub">"By Design"</div>
                        </div>
                    </div>
                </div>
            </div>

            // Scroll hint
            <div class="scroll-hint">
                <div class="scroll-dot"></div>
                <span>"Scroll down"</span>
            </div>
        </section>
    }
}
