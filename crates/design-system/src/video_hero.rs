use leptos::prelude::*;

use crate::parallax::ParallaxFrame;
use crate::rising_lines::RisingLines;

#[component]
pub fn VideoHero(
    #[prop(into)] video: String,
    #[prop(into)] poster: String,
    #[prop(into)] title: String,
    #[prop(optional)] stays_behind: bool,
) -> impl IntoView {
    let section_class = if stays_behind {
        "relative text-white motion-safe:h-[190vh] motion-safe:-mb-[100vh]"
    } else {
        "relative text-white"
    };
    let layer_class = if stays_behind {
        "overflow-clip relative h-svh motion-safe:sticky motion-safe:top-0"
    } else {
        "overflow-clip relative h-svh"
    };
    view! {
        <section class=section_class>
            <div class=layer_class>
                <ParallaxFrame class="absolute inset-0">
                    <img
                        src=poster.clone()
                        alt=""
                        class="object-cover absolute inset-0 size-full"
                    />
                    <video
                        src=video
                        poster=poster
                        autoplay=true
                        muted=true
                        prop:muted=true
                        loop=true
                        playsinline=true
                        class="object-cover absolute inset-0 size-full motion-reduce:hidden"
                    ></video>
                </ParallaxFrame>
                <div class="absolute inset-0 bg-black/20" aria-hidden="true"></div>
                <div class="flex absolute inset-0 justify-center items-center px-4">
                    <h1 class="font-bold text-center font-wordmark text-[clamp(4rem,17vw,17rem)] leading-[0.85] tracking-[0.02em]">
                        <RisingLines lines=vec![title] />
                    </h1>
                </div>
            </div>
        </section>
    }
    .into_any()
}
