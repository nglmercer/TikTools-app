//! Animation presets adapted from midudev/tailwind-animations (MIT,
//! https://github.com/midudev/tailwind-animations): preset shorthands and
//! `@keyframes` bodies for the `animate-*` utilities, plus the delay /
//! duration / fill-mode / iteration / steps / bezier token scales their
//! modifier utilities resolve against. Generated from their `src/index.css`
//! theme and keyframes; built-in `spin`/`ping`/`pulse`/`bounce` stay with
//! the utilitycss compiler, which already emits them.

/// One named animation: utility suffix, `animation` shorthand and the
/// `@keyframes` body (without the outer braces).
pub struct AnimationPreset {
    pub name: &'static str,
    pub shorthand: &'static str,
    pub keyframes: &'static str,
}

pub static ANIMATION_PRESETS: &[AnimationPreset] = &[
    AnimationPreset {
        name: r#"blink"#,
        shorthand: r#"blink 0.5s both"#,
        keyframes: r#"0% { opacity: 0; } 100% { opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"blurred-fade-in"#,
        shorthand: r#"blurred-fade-in 0.9s ease-in-out both"#,
        keyframes: r#"0% { filter: blur(5px); opacity: 0; } 100% { filter: blur(0); opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"bounce-fade-in"#,
        shorthand: r#"bounce-fade-in 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scale(0.5); opacity: 0; } 100% { transform: scale(1); opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"bouncing"#,
        shorthand: r#"bouncing 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateY(0); } 50% { transform: translateY(-10px); } 100% { transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"contract-horizontally"#,
        shorthand: r#"contract-horizontally 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleX(1); } 100% { transform: scaleX(0); }"#,
    },
    AnimationPreset {
        name: r#"contract-vertically"#,
        shorthand: r#"contract-vertically 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleY(1); } 100% { transform: scaleY(0); }"#,
    },
    AnimationPreset {
        name: r#"dancing"#,
        shorthand: r#"dancing 1s ease-in-out both"#,
        keyframes: r#"0% { transform: skew(0deg); } 25% { transform: skew(-40deg); } 50% { transform: skew(40deg); } 75% { transform: skew(-40deg); } 100% { transform: skew(0deg); }"#,
    },
    AnimationPreset {
        name: r#"expand-horizontally"#,
        shorthand: r#"expand-horizontally 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleX(0); } 100% { transform: scaleX(1); }"#,
    },
    AnimationPreset {
        name: r#"expand-vertically"#,
        shorthand: r#"expand-vertically 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleY(0); } 100% { transform: scaleY(1); }"#,
    },
    AnimationPreset {
        name: r#"fade-in"#,
        shorthand: r#"fade-in 0.6s ease-in both"#,
        keyframes: r#"0% { opacity: 0; } 100% { opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"fade-in-down"#,
        shorthand: r#"fade-in-down 0.6s ease-in-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateY(-20px); } 100% { opacity: 1; transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"fade-in-left"#,
        shorthand: r#"fade-in-left 0.6s ease-in-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateX(20px); } 100% { opacity: 1; transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"fade-in-right"#,
        shorthand: r#"fade-in-right 0.6s ease-in-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateX(-20px); } 100% { opacity: 1; transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"fade-in-up"#,
        shorthand: r#"fade-in-up 0.6s ease-in-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateY(20px); } 100% { opacity: 1; transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"fade-out"#,
        shorthand: r#"fade-out 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; } 100% { opacity: 0; }"#,
    },
    AnimationPreset {
        name: r#"fade-out-down"#,
        shorthand: r#"fade-out-down 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: translateY(0); } 100% { opacity: 0; transform: translateY(20px); }"#,
    },
    AnimationPreset {
        name: r#"fade-out-left"#,
        shorthand: r#"fade-out-left 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: translateX(0); } 100% { opacity: 0; transform: translateX(-20px); }"#,
    },
    AnimationPreset {
        name: r#"fade-out-right"#,
        shorthand: r#"fade-out-right 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: translateX(0); } 100% { opacity: 0; transform: translateX(20px); }"#,
    },
    AnimationPreset {
        name: r#"fade-out-up"#,
        shorthand: r#"fade-out-up 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: translateY(0); } 100% { opacity: 0; transform: translateY(-20px); }"#,
    },
    AnimationPreset {
        name: r#"flash"#,
        shorthand: r#"flash 1s ease-in-out both"#,
        keyframes: r#"0% { opacity: 1; } 50% { opacity: 0; } 100% { opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"flip-horizontal"#,
        shorthand: r#"flip-horizontal 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotateY(0deg); } 100% { transform: rotateY(180deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-in-x"#,
        shorthand: r#"flip-in-x 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: rotateY(90deg); } 100% { opacity: 1; transform: rotateY(0deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-in-y"#,
        shorthand: r#"flip-in-y 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: rotateX(90deg); } 100% { opacity: 1; transform: rotateX(0deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-out-x"#,
        shorthand: r#"flip-out-x 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: rotateY(0deg); } 100% { opacity: 0; transform: rotateY(90deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-out-y"#,
        shorthand: r#"flip-out-y 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: rotateX(0deg); } 100% { opacity: 0; transform: rotateX(90deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-vertical"#,
        shorthand: r#"flip-vertical 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotateX(0deg); } 100% { transform: rotateX(180deg); }"#,
    },
    AnimationPreset {
        name: r#"flip-x"#,
        shorthand: r#"flip-x 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleX(1); } 50% { transform: scaleX(-1); } 100% { transform: scaleX(1); }"#,
    },
    AnimationPreset {
        name: r#"flip-y"#,
        shorthand: r#"flip-y 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scaleY(1); } 50% { transform: scaleY(-1); } 100% { transform: scaleY(1); }"#,
    },
    AnimationPreset {
        name: r#"float"#,
        shorthand: r#"float 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateY(0); } 50% { transform: translateY(-10px); } 100% { transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"hang"#,
        shorthand: r#"hang 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateY(-20px); } 50% { transform: translateY(0); } 100% { transform: translateY(-20px); }"#,
    },
    AnimationPreset {
        name: r#"heartbeat"#,
        shorthand: r#"heartbeat 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scale(1); } 25% { transform: scale(1.1); } 50% { transform: scale(1); } 75% { transform: scale(0.9); } 100% { transform: scale(1); }"#,
    },
    AnimationPreset {
        name: r#"horizontal-bounce"#,
        shorthand: r#"horizontal-bounce 0.6s ease-in-out both"#,
        keyframes: r#"0%, 100% { transform: translateX(0); } 50% { transform: translateX(20px); }"#,
    },
    AnimationPreset {
        name: r#"horizontal-vibration"#,
        shorthand: r#"horizontal-vibration 0.3s linear infinite both"#,
        keyframes: r#"0% { transform: translateX(0); } 25% { transform: translateX(5px); } 50% { transform: translateX(-5px); } 75% { transform: translateX(5px); } 100% { transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"impulse-rotation-left"#,
        shorthand: r#"impulse-rotation-left 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 50% { transform: rotate(40deg); } 100% { transform: rotate(-360deg); }"#,
    },
    AnimationPreset {
        name: r#"impulse-rotation-right"#,
        shorthand: r#"impulse-rotation-right 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 50% { transform: rotate(-40deg); } 100% { transform: rotate(360deg); }"#,
    },
    AnimationPreset {
        name: r#"jelly"#,
        shorthand: r#"jelly 1s ease-out forwards"#,
        keyframes: r#"0% { transform: scale(1, 1); } 20% { transform: scale(1.25, 0.75); } 40% { transform: scale(0.75, 1.25); } 60% { transform: scale(1.15, 0.85); } 75% { transform: scale(0.95, 1.05); } 85% { transform: scale(1.05, 0.95); } 92% { transform: scale(1, 1.02); } 100% { transform: scale(1, 1); }"#,
    },
    AnimationPreset {
        name: r#"jiggle"#,
        shorthand: r#"jiggle 0.5s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(-3deg); } 50% { transform: rotate(3deg); } 100% { transform: rotate(-3deg); }"#,
    },
    AnimationPreset {
        name: r#"jump"#,
        shorthand: r#"jump 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateY(0); } 50% { transform: translateY(-20px); } 100% { transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"pop"#,
        shorthand: r#"pop 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scale(1); } 50% { transform: scale(1.1); } 100% { transform: scale(1); }"#,
    },
    AnimationPreset {
        name: r#"pulse-fade-in"#,
        shorthand: r#"pulse-fade-in 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scale(0.9); opacity: 0; } 50% { transform: scale(1.05); opacity: 0.5; } 100% { transform: scale(1); opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"pulsing"#,
        shorthand: r#"pulsing 1s ease-in-out both"#,
        keyframes: r#"0% { transform: scale(1); } 50% { transform: scale(1.1); } 100% { transform: scale(1); }"#,
    },
    AnimationPreset {
        name: r#"roll-in"#,
        shorthand: r#"roll-in 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateX(-20px) rotate(-120deg); } 100% { transform: translateX(0) rotate(0); }"#,
    },
    AnimationPreset {
        name: r#"roll-out"#,
        shorthand: r#"roll-out 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateX(0) rotate(0); } 100% { transform: translateX(20px) rotate(120deg); }"#,
    },
    AnimationPreset {
        name: r#"rotate-180"#,
        shorthand: r#"rotate-180 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 100% { transform: rotate(180deg); }"#,
    },
    AnimationPreset {
        name: r#"rotate-360"#,
        shorthand: r#"rotate-360 1s linear both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 100% { transform: rotate(360deg); }"#,
    },
    AnimationPreset {
        name: r#"rotate-90"#,
        shorthand: r#"rotate-90 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 100% { transform: rotate(90deg); }"#,
    },
    AnimationPreset {
        name: r#"rotate-in"#,
        shorthand: r#"rotate-in 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: rotate(-90deg); } 100% { opacity: 1; transform: rotate(0deg); }"#,
    },
    AnimationPreset {
        name: r#"rotate-out"#,
        shorthand: r#"rotate-out 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: rotate(0deg); } 100% { opacity: 0; transform: rotate(90deg); }"#,
    },
    AnimationPreset {
        name: r#"rotational-wave"#,
        shorthand: r#"rotational-wave 2s ease-in-out infinite both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 25% { transform: rotate(10deg); } 50% { transform: rotate(-10deg); } 75% { transform: rotate(10deg); } 100% { transform: rotate(0deg); }"#,
    },
    AnimationPreset {
        name: r#"rubber-band"#,
        shorthand: r#"rubber-band 1s ease-in-out both"#,
        keyframes: r#"0% { transform: scale(1); } 30% { transform: scale(1.25); } 40% { transform: scale(0.75); } 50% { transform: scale(1.15); } 65% { transform: scale(0.95); } 75% { transform: scale(1.05); } 100% { transform: scale(1); }"#,
    },
    AnimationPreset {
        name: r#"scale"#,
        shorthand: r#"scale 0.6s ease-out both"#,
        keyframes: r#"0% { transform: scale(1); } 100% { transform: scale(1.10); }"#,
    },
    AnimationPreset {
        name: r#"shake"#,
        shorthand: r#"shake 0.5s ease-in-out both"#,
        keyframes: r#"0% { transform: translateX(0); } 25% { transform: translateX(-10px); } 50% { transform: translateX(10px); } 75% { transform: translateX(-10px); } 100% { transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"sink"#,
        shorthand: r#"sink 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateY(-10px); } 50% { transform: translateY(0); } 100% { transform: translateY(-10px); }"#,
    },
    AnimationPreset {
        name: r#"skew"#,
        shorthand: r#"skew 0.5s ease-in-out both"#,
        keyframes: r#"0% { transform: skew(0deg); } 100% { transform: skew(20deg); }"#,
    },
    AnimationPreset {
        name: r#"skew-right"#,
        shorthand: r#"skew-right 0.5s ease-in-out both"#,
        keyframes: r#"0% { transform: skew(0deg); } 100% { transform: skew(-20deg); }"#,
    },
    AnimationPreset {
        name: r#"slide-in-bottom"#,
        shorthand: r#"slide-in-bottom 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateY(var(--tw-anim-slide-distance, 20px)); } 100% { transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"slide-in-left"#,
        shorthand: r#"slide-in-left 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateX(calc(var(--tw-anim-slide-distance, 20px) * -1)); } 100% { transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"slide-in-right"#,
        shorthand: r#"slide-in-right 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateX(var(--tw-anim-slide-distance, 20px)); } 100% { transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"slide-in-top"#,
        shorthand: r#"slide-in-top 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateY(calc(var(--tw-anim-slide-distance, 20px) * -1)); } 100% { transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"slide-out-bottom"#,
        shorthand: r#"slide-out-bottom 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateY(0); } 100% { transform: translateY(var(--tw-anim-slide-distance, 20px)); }"#,
    },
    AnimationPreset {
        name: r#"slide-out-left"#,
        shorthand: r#"slide-out-left 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateX(0); } 100% { transform: translateX(calc(var(--tw-anim-slide-distance, 20px) * -1)); }"#,
    },
    AnimationPreset {
        name: r#"slide-out-right"#,
        shorthand: r#"slide-out-right 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateX(0); } 100% { transform: translateX(var(--tw-anim-slide-distance, 20px)); }"#,
    },
    AnimationPreset {
        name: r#"slide-out-top"#,
        shorthand: r#"slide-out-top 0.6s ease-out both"#,
        keyframes: r#"0% { transform: translateY(0); } 100% { transform: translateY(calc(var(--tw-anim-slide-distance, 20px) * -1)); }"#,
    },
    AnimationPreset {
        name: r#"slide-rotate-in"#,
        shorthand: r#"slide-rotate-in 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateX(-20px) rotate(-90deg); } 100% { opacity: 1; transform: translateX(0) rotate(0deg); }"#,
    },
    AnimationPreset {
        name: r#"slide-rotate-out"#,
        shorthand: r#"slide-rotate-out 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: translateX(0) rotate(0deg); } 100% { opacity: 0; transform: translateX(20px) rotate(90deg); }"#,
    },
    AnimationPreset {
        name: r#"slide-up-fade"#,
        shorthand: r#"slide-up-fade 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: translateY(50px); } 100% { opacity: 1; transform: translateY(0); }"#,
    },
    AnimationPreset {
        name: r#"spin-clockwise"#,
        shorthand: r#"spin-clockwise 0.6s linear both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 100% { transform: rotate(360deg); }"#,
    },
    AnimationPreset {
        name: r#"spin-counter-clockwise"#,
        shorthand: r#"spin-counter-clockwise 0.6s linear both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 100% { transform: rotate(-360deg); }"#,
    },
    AnimationPreset {
        name: r#"squeeze"#,
        shorthand: r#"squeeze 0.6s ease-in-out both"#,
        keyframes: r#"0%, 100% { transform: scale(1, 1); } 50% { transform: scale(1.1, 0.9); }"#,
    },
    AnimationPreset {
        name: r#"sway"#,
        shorthand: r#"sway 0.6s ease-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 50% { transform: rotate(15deg); } 100% { transform: rotate(0deg); }"#,
    },
    AnimationPreset {
        name: r#"swing"#,
        shorthand: r#"swing 1s ease-in-out both"#,
        keyframes: r#"0% { transform: rotate(0deg); } 50% { transform: rotate(15deg); } 100% { transform: rotate(0deg); }"#,
    },
    AnimationPreset {
        name: r#"swing-drop-in"#,
        shorthand: r#"swing-drop-in 0.6s ease-out both"#,
        keyframes: r#"0% { transform: rotate(-30deg) translateY(-50px); opacity: 0; } 100% { transform: rotate(0deg) translateY(0); opacity: 1; }"#,
    },
    AnimationPreset {
        name: r#"tada"#,
        shorthand: r#"tada 1s ease-in-out both"#,
        keyframes: r#"0% { transform: scale(1); } 10% { transform: scale(0.9) rotate(-3deg); } 20% { transform: scale(0.9) rotate(-3deg); } 30% { transform: scale(1.1) rotate(3deg); } 40% { transform: scale(1.1) rotate(-3deg); } 50% { transform: scale(1.1) rotate(3deg); } 60% { transform: scale(1.1) rotate(-3deg); } 70% { transform: scale(1.1) rotate(3deg); } 80% { transform: scale(1.1) rotate(3deg); } 90% { transform: scale(1.1) rotate(3deg); } 100% { transform: scale(1) rotate(0); }"#,
    },
    AnimationPreset {
        name: r#"tilt"#,
        shorthand: r#"tilt 0.6s ease-in-out both"#,
        keyframes: r#"0% { transform: rotateY(0deg); } 50% { transform: rotateY(20deg); } 100% { transform: rotateY(0deg); }"#,
    },
    AnimationPreset {
        name: r#"vertical-bounce"#,
        shorthand: r#"vertical-bounce 0.6s ease-in-out both"#,
        keyframes: r#"0%, 100% { transform: translateY(0); } 50% { transform: translateY(-20px); }"#,
    },
    AnimationPreset {
        name: r#"wobble"#,
        shorthand: r#"wobble 1s ease-in-out both"#,
        keyframes: r#"0% { transform: translateX(0); } 15% { transform: translateX(-20px); } 30% { transform: translateX(20%); } 45% { transform: translateX(-15%); } 60% { transform: translateX(20px); } 75% { transform: translateX(-5%); } 100% { transform: translateX(0); }"#,
    },
    AnimationPreset {
        name: r#"zoom-in"#,
        shorthand: r#"zoom-in 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 0; transform: scale(.5); } 100% { opacity: 1; transform: scale(1); }"#,
    },
    AnimationPreset {
        name: r#"zoom-out"#,
        shorthand: r#"zoom-out 0.6s ease-out both"#,
        keyframes: r#"0% { opacity: 1; transform: scale(1); } 100% { opacity: 0; transform: scale(.5); }"#,
    },
];

pub static ANIMATION_DELAYS: &[(&str, &str)] = &[
    (r#"0"#, r#"0ms"#),
    (r#"100"#, r#"100ms"#),
    (r#"1000"#, r#"1000ms"#),
    (r#"150"#, r#"150ms"#),
    (r#"200"#, r#"200ms"#),
    (r#"250"#, r#"250ms"#),
    (r#"300"#, r#"300ms"#),
    (r#"400"#, r#"400ms"#),
    (r#"500"#, r#"500ms"#),
    (r#"700"#, r#"700ms"#),
    (r#"800"#, r#"800ms"#),
    (r#"900"#, r#"900ms"#),
    (r#"none"#, r#"0ms"#),
];

pub static ANIMATION_DURATIONS: &[(&str, &str)] = &[
    (r#"0"#, r#"0ms"#),
    (r#"100"#, r#"100ms"#),
    (r#"1000"#, r#"1000ms"#),
    (r#"150"#, r#"150ms"#),
    (r#"200"#, r#"200ms"#),
    (r#"250"#, r#"250ms"#),
    (r#"300"#, r#"300ms"#),
    (r#"400"#, r#"400ms"#),
    (r#"500"#, r#"500ms"#),
    (r#"700"#, r#"700ms"#),
    (r#"800"#, r#"800ms"#),
    (r#"900"#, r#"900ms"#),
    (r#"fast"#, r#"200ms"#),
    (r#"faster"#, r#"100ms"#),
    (r#"none"#, r#"0ms"#),
    (r#"normal"#, r#"300ms"#),
    (r#"slow"#, r#"400ms"#),
    (r#"slower"#, r#"500ms"#),
];

pub static ANIMATION_FILL_MODES: &[(&str, &str)] = &[
    (r#"backwards"#, r#"backwards"#),
    (r#"both"#, r#"both"#),
    (r#"forwards"#, r#"forwards"#),
    (r#"none"#, r#"none"#),
];

pub static ANIMATION_ITERATION_COUNTS: &[(&str, &str)] = &[
    (r#"infinite"#, r#"infinite"#),
    (r#"none"#, r#"0"#),
    (r#"once"#, r#"1"#),
    (r#"thrice"#, r#"3"#),
    (r#"twice"#, r#"2"#),
];

pub static ANIMATION_STEPS: &[(&str, &str)] = &[
    (r#"modern"#, r#"24"#),
    (r#"none"#, r#"0"#),
    (r#"normal"#, r#"16"#),
    (r#"retro"#, r#"8"#),
];

pub static ANIMATION_BEZIERS: &[(&str, &str)] = &[
    (r#"back-in"#, r#"cubic-bezier(0.6, -0.28, 0.735, 0.045)"#),
    (
        r#"back-in-out"#,
        r#"cubic-bezier(0.68, -0.55, 0.265, 1.55)"#,
    ),
    (r#"back-out"#, r#"cubic-bezier(0.175, 0.885, 0.32, 1.275)"#),
    (r#"circ-in"#, r#"cubic-bezier(0.6, 0.04, 0.98, 0.335)"#),
    (
        r#"circ-in-out"#,
        r#"cubic-bezier(0.785, 0.135, 0.15, 0.86)"#,
    ),
    (r#"circ-out"#, r#"cubic-bezier(0.075, 0.82, 0.165, 1)"#),
    (r#"cubic-in"#, r#"cubic-bezier(0.55, 0.055, 0.675, 0.19)"#),
    (r#"cubic-in-out"#, r#"cubic-bezier(0.645, 0.045, 0.355, 1)"#),
    (r#"cubic-out"#, r#"cubic-bezier(0.215, 0.61, 0.355, 1)"#),
    (r#"expo-in"#, r#"cubic-bezier(0.95, 0.05, 0.795, 0.035)"#),
    (r#"expo-in-out"#, r#"cubic-bezier(1, 0, 0, 1)"#),
    (r#"expo-out"#, r#"cubic-bezier(0.19, 1, 0.22, 1)"#),
    (r#"quad-in"#, r#"cubic-bezier(0.55, 0.085, 0.68, 0.53)"#),
    (
        r#"quad-in-out"#,
        r#"cubic-bezier(0.455, 0.03, 0.515, 0.955)"#,
    ),
    (r#"quad-out"#, r#"cubic-bezier(0.25, 0.46, 0.45, 0.94)"#),
    (r#"quart-in"#, r#"cubic-bezier(0.895, 0.03, 0.685, 0.22)"#),
    (r#"quart-in-out"#, r#"cubic-bezier(0.77, 0, 0.175, 1)"#),
    (r#"quart-out"#, r#"cubic-bezier(0.165, 0.84, 0.44, 1)"#),
    (r#"quint-in"#, r#"cubic-bezier(0.755, 0.05, 0.855, 0.06)"#),
    (r#"quint-in-out"#, r#"cubic-bezier(0.86, 0, 0.07, 1)"#),
    (r#"quint-out"#, r#"cubic-bezier(0.23, 1, 0.32, 1)"#),
    (r#"sine-in"#, r#"cubic-bezier(0.12, 0, 0.39, 0)"#),
    (r#"sine-in-out"#, r#"cubic-bezier(0.445, 0.05, 0.55, 0.95)"#),
    (r#"sine-out"#, r#"cubic-bezier(0.39, 0.575, 0.565, 1)"#),
];
