//! Sidebar-only companion card to [`super`]: the classic Audio card keeps
//! its stock sidebar view, while this separate widget ("Per-app output")
//! lists every app stream (paused ones dimmed at the bottom) with a volume
//! slider, mute pill and direct output-device chips. A chip click sends all
//! of the app's live streams straight to that output. Lives on a sidebar
//! tab under its own plugin id, never in the bar or the sound panel.

use super::*;
use gpui::StatefulInteractiveElement as _;

pub const ID: &str = "audio-router";

const ROUTER_OUT_SLIDER: &str = "router-side-out";
const ROUTER_IN_SLIDER: &str = "router-side-in";

const SIDEBAR_KIND_GAP_PX: f32 = 2.0;
const SIDEBAR_CHIP_H: f32 = 26.0;
const SIDEBAR_CHIP_GAP: f32 = 6.0;
const SIDEBAR_CHIP_PAD_X: f32 = 6.0;
const SIDEBAR_APP_GAP: f32 = 12.0;
const SIDEBAR_LABEL_WORDS: usize = 2;
const SIDEBAR_PAUSED_OPACITY: f32 = 0.65;
const SIDEBAR_CHIP_ACTIVE_ALPHA: f32 = 0.24;
const SIDEBAR_CHIP_ACTIVE_HOVER_ALPHA: f32 = 0.32;
const SIDEBAR_CHIP_IDLE_ALPHA: f32 = 0.08;
const SIDEBAR_CHIP_IDLE_HOVER_ALPHA: f32 = 0.16;

struct SideOutput {
    index: u32,
    name: String,
    short: String,
}

/// A compact label for an output chip ("Corsair VOID", "Built-in Audio", "HDMI 27E6QCA");
/// a user's own label from `[audio.device_labels]` always wins.
fn short_out_label(d: &mandara_services::audio::Device, cx: &App) -> String {
    let cfg = crate::state::config(cx).read(cx).get();
    if let Some(custom) = cfg.audio.device_labels.get(&d.name).filter(|s| !s.trim().is_empty()) {
        return custom.trim().to_string();
    }
    let description = &d.description;
    let lower = description.to_lowercase();
    if let (Some(open), Some(close)) = (description.rfind('['), description.rfind(']')) {
        if close > open + 1 {
            let model = description[open + 1..close].trim();
            if lower.contains("hdmi") || lower.contains("displayport") {
                return format!("HDMI {model}");
            }
        }
    }
    let mut cleaned = description.clone();
    for noise in ["Analog Stereo", "Digital Stereo", "Stereo", "Analog", "Digital", "USB"] {
        cleaned = cleaned.replace(noise, " ");
    }
    let words: Vec<&str> = cleaned.split_whitespace().filter(|w| !w.starts_with('(') && !w.starts_with('[')).collect();
    if words.is_empty() {
        return if d.name.contains("hdmi") { "HDMI".to_string() } else { t("Output").to_string() };
    }
    words.iter().take(SIDEBAR_LABEL_WORDS).copied().collect::<Vec<_>>().join(" ")
}

/// One output chip: a single click sends the app's streams straight to that device.
fn out_chip(id: SharedString, label: String, active: bool, palette: &MandaraPalette, on_click: impl Fn(&mut App) + 'static) -> AnyElement {
    let (bg, hover_bg, fg) = if active {
        (palette.primary.with_alpha(SIDEBAR_CHIP_ACTIVE_ALPHA), palette.primary.with_alpha(SIDEBAR_CHIP_ACTIVE_HOVER_ALPHA), readable(palette.primary, palette))
    } else {
        (palette.on_surface_variant.with_alpha(SIDEBAR_CHIP_IDLE_ALPHA), palette.on_surface_variant.with_alpha(SIDEBAR_CHIP_IDLE_HOVER_ALPHA), palette.on_surface_variant)
    };
    div()
        .id(id)
        .flex_1()
        .min_w(px(0.0))
        .h(px(SIDEBAR_CHIP_H))
        .rounded_full()
        .bg(bg.hsla())
        .hover(move |s| s.bg(hover_bg.hsla()))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .px(px(SIDEBAR_CHIP_PAD_X))
        .cursor_pointer()
        .text_size(px(text::LABEL))
        .font_weight(if active { FontWeight::BOLD } else { FontWeight::MEDIUM })
        .text_color(fg.hsla())
        .child(div().truncate().child(label))
        .on_click(move |_, _, cx| on_click(cx))
        .into_any_element()
}

/// Per-app mixer rows with direct output picker chip rows under each slider.
fn router_apps(rows: &[apps::AppGroup], rc: &RowCx<'_>, cx: &App) -> AnyElement {
    let palette = rc.palette;
    let outputs: Vec<SideOutput> = rc.outputs.iter().map(|d| SideOutput { index: d.index, name: d.name.clone(), short: short_out_label(d, cx) }).collect();
    let items = rows.iter().enumerate().map(|(i, g)| {
        let gap = if i == 0 { 0.0 } else { SIDEBAR_APP_GAP };
        let (volume, muted) = (apps::shown_volume(g, rc), rc.tap.borrow().muted(g));
        let out_label = outputs.iter().find(|o| o.index == g.sink).map(|o| o.short.clone()).unwrap_or_default();
        let subtitle = if g.corked {
            if out_label.is_empty() { t("Paused").to_string() } else { format!("{} · {out_label}", t("Paused")) }
        } else {
            out_label
        };
        let head = div()
            .row()
            .items_center()
            .gap(px(tokens::SM))
            .child(crate::plugins::workspaces::app_icon(&g.icon_key, SIDEBAR_APP_ICON_PX, palette.on_surface, false, palette))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_size(px(text::BODY_S)).font_weight(FontWeight::MEDIUM).child(g.name.clone()))
                    .when(!subtitle.is_empty(), |el| el.child(div().truncate().text_size(px(text::LABEL)).text_color(palette.on_surface_variant.hsla()).child(subtitle))),
            )
            .child(apps::percent(volume, muted || rc.all_muted, palette))
            .child(apps::mute_pill(g, rc));
        div()
            .flex()
            .flex_col()
            .gap(px(SIDEBAR_ROW_GAP_PX))
            .pt(px(gap))
            .when(g.corked, |el| el.opacity(SIDEBAR_PAUSED_OPACITY))
            .child(head)
            .child(apps::app_slider(g, rc))
            .when(outputs.len() > 1, |el| {
                let chips = outputs.iter().map(|o| {
                    let indices = g.indices.clone();
                    let target = o.name.clone();
                    let label = o.short.clone();
                    out_chip(
                        SharedString::from(format!("router-chip-{}-{}", g.key, o.index)),
                        label,
                        o.index == g.sink,
                        palette,
                        move |cx| send(cx, AudioCommand::MoveStreams(indices.clone(), target.clone())),
                    )
                });
                el.child(div().row().gap(px(SIDEBAR_CHIP_GAP)).children(chips))
            })
    });
    div()
        .flex()
        .flex_col()
        .gap(px(tokens::SM))
        .child(div().flex().items_center().text_size(px(KIND_TEXT_PX)).font_weight(FontWeight::BOLD).text_color(readable(palette.primary, palette).hsla()).child(t("APPS")))
        .children(items)
        .into_any_element()
}

pub fn register(r: &mut PluginRegistry) {
    r.register(PluginManifest::builtin(ID, tk("Per-app output"), tk("Send apps to their own output"), None), |window, cx, panel_cx| {
        let apps_tap = AppsTap::shared();
        let side_picker = Rc::new(RefCell::new(device_picker::State::default()));
        let close_side_picker = side_picker.clone();
        let monitor = panel_cx.monitor().to_string();
        let sidebar = domain_view_observing(
            Domains::AUDIO.union(Domains::MEDIA),
            None,
            move |cx| {
                Some(cx.observe(&crate::state::shell(cx), move |_, shell, cx| {
                    if !shell.read(cx).sidebar_visible_on(&monitor) && !crate::state::config(cx).read(cx).get().sidebar.pinned() {
                        close_side_picker.borrow_mut().close();
                    }
                }))
            },
            move |palette, window, cx| {
                let snapshot = AppsTap::snapshot(&apps_tap, window, cx);
                redraw_in(apps::KEEPALIVE, window, cx);
                let mut app_rows: Vec<apps::AppGroup> = snapshot.groups.iter().filter(|g| !is_effect(g)).cloned().collect();
                app_rows.sort_by_key(|g| g.corked);
                let lim = limit(cx);
                let sound = output_sound(Kind::Volume, true, true, window, cx);
                let names = {
                    let s = &hub(cx).read(cx).audio;
                    (device_name(&s.output, t("Output"), cx), device_name(&s.input, t("Microphone"), cx))
                };
                let s = &hub(cx).read(cx).audio;
                let row = |id: &'static str, kind: &'static str, ch: &Channel, devices: device_picker::Controls, set: fn(f32) -> AudioCommand, mic: bool| {
                    let volume = shown_volume(id, ch, lim);
                    let icon_name = match (mic, ch.muted) {
                        (true, true) => "mic-off",
                        (true, false) => "mic",
                        (false, muted) => volume_icon(volume, muted),
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(SIDEBAR_ROW_GAP_PX))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(SIDEBAR_KIND_GAP_PX))
                                .child(div().text_size(px(KIND_TEXT_PX)).font_weight(FontWeight::BOLD).text_color(readable(palette.primary, palette).hsla()).child(kind))
                                .child(
                                    div()
                                        .row()
                                        .items_center()
                                        .gap(px(tokens::SM))
                                        .child(div().flex_1().min_w(px(0.0)).truncate().text_size(px(text::BODY_S)).child(devices.name))
                                        .child(div().font_features(tabular_nums()).text_size(px(text::BODY_S)).text_color(palette.on_surface_variant.hsla()).child(volume_text(volume))),
                                ),
                        )
                        .children(devices.list)
                        .child(volume_slider(id, ch.volume / lim, icon_name, ch.muted, sound.filter(|_| !mic), palette, move |v, _, cx| write(cx, set(v * lim))))
                };
                let out_devices = device_picker::controls("router-out-device", device_picker::Kind::Output, names.0, &snapshot, &side_picker, palette, cx);
                let in_devices = device_picker::controls("router-in-device", device_picker::Kind::Input, names.1, &snapshot, &side_picker, palette, cx);
                let player = player_level(&snapshot.groups, hub(cx).read(cx).media.as_ref());
                let out_list = visible_outputs(&snapshot.outputs, cx);
                let default_sink = snapshot.outputs.iter().find(|d| d.is_default).map(|d| d.index);
                let rc = RowCx { tap: &apps_tap, limit: lim, all_muted: s.all_muted, outputs: &out_list, default_sink, palette, id_prefix: "router-app", player };
                let app_list = (!app_rows.is_empty()).then(|| router_apps(&app_rows, &rc, cx));
                card(palette)
                    .flex()
                    .flex_col()
                    .gap(px(tokens::MD))
                    .child(row(ROUTER_OUT_SLIDER, t("OUTPUT"), &s.output, out_devices, AudioCommand::SetVolume, false))
                    .child(row(ROUTER_IN_SLIDER, t("MICROPHONE"), &s.input, in_devices, AudioCommand::SetMicVolume, true))
                    .when_some(app_list, |el, list| el.child(list))
                    .when(!s.available, |el| el.opacity(UNAVAILABLE_OPACITY))
                    .into_any_element()
            },
            window,
            cx,
        );
        PluginInstance { bar: None, panel: None, sidebar: Some(sidebar), on_click: None, on_secondary_click: None }
    });
    r.sidebar_card(ID, mandara_plugins::CardRelease::Views);
}
