use leptos::prelude::*;

#[component]
pub fn AboutSection() -> impl IntoView {
    view! {
        <section class="about section" id="about">
            <div class="container">
                <div class="section-header text-center animate-fade-in-up">
                    <span class="section-label">"Why Rust Tanzania?"</span>
                    <h2 class="section-title">
                        "A Community Built on "<span class="gradient-text">"Strong Foundations"</span>
                    </h2>
                    <p class="section-subtitle mx-auto">
                        "We believe in open learning, collaboration, and pushing the boundaries of what's possible with the Rust programming language."
                    </p>
                </div>

                <div class="pillars-grid animate-fade-in-up delay-2">
                    <PillarCard
                        icon="🌍"
                        title="Local Community"
                        description="We are Tanzania's first dedicated Rust community — connecting developers across Dar es Salaam, Arusha, Dodoma and beyond through meetups, workshops, and online discussions."
                        color="primary"
                    />
                    <PillarCard
                        icon="📚"
                        title="Learn Together"
                        description="From beginners curious about systems programming to seasoned engineers exploring Rust's type system — we host learning sessions, code reviews, and pair programming sessions."
                        color="accent"
                    />
                    <PillarCard
                        icon="🤝"
                        title="Open Source"
                        description="We contribute to open-source Rust projects and build local solutions. Every member is encouraged to share code, write blog posts, and grow the African open-source ecosystem."
                        color="purple"
                    />
                    <PillarCard
                        icon="🚀"
                        title="Career Growth"
                        description="Rust skills are in high demand globally. We help members prepare for international opportunities through technical mentorship, portfolio projects, and industry networking."
                        color="green"
                    />
                    <PillarCard
                        icon="🎯"
                        title="Regular Events"
                        description="Monthly meetups, online workshops, hackathons, and study groups. Our events are beginner-friendly, in English and Swahili, and always free to attend."
                        color="primary"
                    />
                    <PillarCard
                        icon="💡"
                        title="Innovation"
                        description="We explore Rust's applications in WebAssembly, embedded systems, blockchain, and cloud-native infrastructure — bringing cutting-edge technology to East Africa."
                        color="accent"
                    />
                </div>
            </div>
        </section>
    }
}

#[component]
fn PillarCard(
    icon: &'static str,
    title: &'static str,
    description: &'static str,
    color: &'static str,
) -> impl IntoView {
    let card_class = format!("pillar-card glass pillar-card--{}", color);

    view! {
        <div class=card_class>
            <div class="pillar-icon">{icon}</div>
            <h3 class="pillar-title">{title}</h3>
            <p class="pillar-desc">{description}</p>
            <div class="pillar-arrow">"→"</div>
        </div>
    }
}
