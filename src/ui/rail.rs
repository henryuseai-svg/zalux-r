//! Thanh điều hướng dọc 64px bên trái của Zalux (GPUI).
//!
//! - Trên cùng: Avatar chính mình (`42×42` tròn + chấm online xanh `10px`) bấm mở thẻ hồ sơ cá nhân
//!   qua `social_actions::open_person_card`.
//! - Đúng 4 tab điều hướng (`RAIL_TABS`):
//!   0: Tin nhắn (`Chat` + huy hiệu đỏ tổng chưa đọc `99+`)
//!   1: Bạn bè (`UserPlus` — tự nạp danh bạ & lời mời khi bấm)
//!   2: Thông báo (`Bell` + huy hiệu đỏ thông báo chưa xem — tự nạp thông báo khi bấm)
//!   4: Thùng rác (`Trash` + huy hiệu phụ số tin trong thùng rác — tự làm mới bộ đệm khi bấm)
//! - Dưới cùng: `flex_1()` spacer, lối tắt **Tài liệu của tôi** (`Cloud`) rồi nút **Thiết lập Zalux** (`Settings`), cùng cỡ 42×42 bo 11px.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Entity, Hsla, PathBuilder, SharedString, Window, canvas, div,
    point, px,
};
use gpui_component::tooltip::Tooltip;

use crate::api;
use crate::app::{AppEvent, AppStore, chat_actions, social_actions};
use crate::i18n::{Lang, t};
use crate::ui::common::{count_badge, render_avatar};
use crate::ui::icons::{IconKind, icon};
use crate::ui::theme::{Palette, hex, hexa, palette};

/// 4 tab thanh điều hướng trái: Tin nhắn · Bạn bè · Thông báo · Thùng rác.
#[allow(dead_code)]
pub const RAIL_TABS: &[(usize, &str, &str)] = &[
    (0, "Tin nhắn", "chat"),
    (1, "Bạn bè", "user-plus"),
    (2, "Thông báo", "bell"),
    (4, "Thùng rác", "trash"),
];

pub fn rail_tab_label(tab: usize, lang: Lang) -> &'static str {
    match tab {
        0 => t(lang, "Tin nhắn", "Messages"),
        1 => t(lang, "Bạn bè", "Contacts"),
        2 => t(lang, "Thông báo", "Notifications"),
        4 => t(lang, "Tin nhắn thu hồi & Thùng rác", "Recalled & Trash"),
        _ => t(lang, "Tin nhắn", "Messages"),
    }
}

fn format_badge(n: i64) -> Option<String> {
    if n <= 0 {
        None
    } else if n > 99 {
        Some("99+".to_string())
    } else {
        Some(n.to_string())
    }
}

#[allow(clippy::too_many_arguments)]
fn rail_nav_btn(
    id: &'static str,
    tooltip: &'static str,
    kind: IconKind,
    icon_size: f32,
    radius_px: f32,
    active: bool,
    studio: bool,
    badge: Option<String>,
    subtle_badge: bool,
    pal: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    rail_nav_btn_ex(
        id, tooltip, kind, icon_size, radius_px, active, studio, badge, subtle_badge, None, pal, on_click,
    )
}

/// `badge_bg`: `Some` = thanh điều hướng mobile (màu badge theo màu giọt nước + nảy khi số đổi).
#[allow(clippy::too_many_arguments)]
fn rail_nav_btn_ex(
    id: &'static str,
    tooltip: &'static str,
    kind: IconKind,
    icon_size: f32,
    radius_px: f32,
    active: bool,
    studio: bool,
    badge: Option<String>,
    subtle_badge: bool,
    badge_bg: Option<Hsla>,
    pal: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let light_ink_rgb = pal.rail_ink_rgb;
    let (bg, border, icon_color, hover_bg) = if studio {
        if active {
            (
                if pal.is_dark {
                    pal.accent_soft
                } else {
                    pal.rail_active
                },
                if pal.is_dark {
                    hexa(pal.accent_rgb, 0.48)
                } else {
                    hexa(light_ink_rgb, 0.34)
                },
                if pal.is_dark {
                    pal.accent_fg
                } else {
                    pal.rail_ink
                },
                if pal.is_dark {
                    hexa(pal.accent_rgb, 0.24)
                } else {
                    pal.rail_active
                },
            )
        } else {
            (
                if pal.is_dark {
                    hexa(pal.accent_rgb, 0.09)
                } else {
                    hexa(light_ink_rgb, 0.14)
                },
                if pal.is_dark {
                    hexa(pal.accent_rgb, 0.20)
                } else {
                    hexa(light_ink_rgb, 0.24)
                },
                if pal.is_dark {
                    pal.accent_fg
                } else {
                    pal.rail_ink
                },
                if pal.is_dark {
                    hexa(pal.accent_rgb, 0.22)
                } else {
                    hexa(light_ink_rgb, 0.22)
                },
            )
        }
    } else if active {
        (
            pal.rail_active,
            if pal.is_dark {
                pal.accent_border
            } else {
                hexa(light_ink_rgb, 0.24)
            },
            if pal.is_dark {
                pal.accent_fg
            } else {
                pal.rail_ink
            },
            pal.rail_active,
        )
    } else {
        (
            gpui::transparent_black(),
            gpui::transparent_black(),
            pal.rail_fg,
            pal.rail_hover,
        )
    };

    let mut btn = div()
        .id(id)
        .relative()
        .size(px(42.0))
        .rounded(px(radius_px))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .tooltip(move |window, cx| Tooltip::new(tooltip).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .child(icon(kind, icon_size, icon_color));

    if let Some(label) = badge {
        if subtle_badge {
            let (badge_bg, badge_fg) = if pal.is_dark {
                (pal.surface3, pal.muted)
            } else {
                (hexa(pal.rail_ink_rgb, 0.22), pal.rail_ink)
            };
            btn = btn.child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .right(px(2.0))
                    .child(
                        count_badge(label, badge_bg, badge_fg, false)
                            .h(px(15.0))
                            .min_w(px(15.0))
                            .text_size(px(9.0))
                            .line_height(px(9.0)),
                    ),
            );
        } else if let Some(bg) = badge_bg {
            let key = SharedString::from(format!("{id}-badge-{label}"));
            btn = btn.child(
                div()
                    .absolute()
                    .top(px(3.5))
                    .right(px(1.5))
                    .child(count_badge(label, bg, hex(0xffffff), false).border_1().border_color(pal.rail))
                    .with_animation(
                        key,
                        Animation::new(Duration::from_millis(420)),
                        |el, t| el.top(px(3.5 - 6.0 * (std::f32::consts::PI * t).sin())),
                    ),
            );
        } else {
            btn = btn.child(
                div()
                    .absolute()
                    .top(px(1.0))
                    .right(px(1.0))
                    .child(
                        count_badge(label, pal.badge, hex(0xffffff), true)
                            .border_1()
                            .border_color(pal.rail),
                    ),
            );
        }
    }

    btn.into_any_element()
}

/// Dựng thanh điều hướng dọc 64px bên trái (đúng 4 tab + avatar trên cùng + Cloud & Thiết lập dưới cùng).
/// Trạng thái hiệu ứng trượt vòm notch của thanh điều hướng mobile: vị trí cũ → mới (0..=4).
#[derive(Clone, Copy)]
pub struct DockAnim {
    pub prev: usize,
    pub cur: usize,
    pub gen: u64,
}

fn ease_out_back(t: f32) -> f32 {
    let (c1, c3) = (1.70158_f32, 2.70158_f32);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// `bottom_bar = Some(..)`: viên nang điều hướng nổi cho giao diện mobile (cửa sổ hẹp), thay cho Rail dọc.
pub fn render_rail(
    store: &Entity<AppStore>,
    window: &mut Window,
    bottom_bar: Option<DockAnim>,
    cx: &mut App,
) -> AnyElement {
    let (
        lang,
        pal,
        my_uid,
        avatar,
        me_name,
        current_tab,
        total_unread,
        unseen_notifs,
        trash_count,
        settings_open,
        has_update_notice,
        update_ready,
        update_version,
        cloud_active,
    ) = {
        let s = store.read(cx);
        let pal = palette(&s.shell_settings.theme);
        let avatar = if s.me.avatar.is_empty() {
            s.qr_avatar.clone()
        } else {
            s.me.avatar.clone()
        };
        let trash_count = s
            .hidden_msgs_cache
            .iter()
            .filter(|item| item.trashed)
            .count() as i64;
        let has_update_notice = s.update_state.has_update_notice();
        let update_ready = matches!(
            s.update_state.phase,
            crate::system::updater::UpdatePhase::ReadyToRestart { .. }
        );
        let update_version = s.update_state.available_version().map(str::to_string);
        let cloud_active = s.rail_tab == 0
            && chat_actions::resolve_cloud_id(s)
                .is_some_and(|c| s.active.as_deref() == Some(c.as_str()));
        (
            s.lang(),
            pal,
            s.my_uid.clone(),
            avatar,
            s.me.name.clone(),
            s.rail_tab,
            s.unread_total(),
            s.unread_notifications_count() as i64,
            trash_count,
            s.settings_open,
            has_update_notice,
            update_ready,
            update_version,
            cloud_active,
        )
    };

    let (drop_primary, avatar_menu_open) = {
        let s = store.read(cx);
        (s.shell_settings.sidebar_droplet_color == "primary", s.mobile_avatar_menu)
    };
    let badge_bg: Option<Hsla> = bottom_bar.map(|_| if drop_primary { pal.accent } else { hex(0xe11d48) });
    let display_name = if me_name.trim().is_empty() {
        "Zalux".to_string()
    } else {
        me_name.clone()
    };

    // Avatar chính mình 42×42 + chấm xanh online 10px ở góc dưới-phải.
    // Bấm mở thẻ hồ sơ cá nhân qua `social_actions::open_person_card`.
    let my_uid_dock = my_uid.clone();
    let me_name_dock = me_name.clone();
    let st_me = store.clone();
    let uid_click = my_uid;
    let name_click = me_name;
    let av_click = avatar.clone();
    let me_ring = if pal.is_dark {
        pal.accent_border
    } else {
        hexa(pal.rail_ink_rgb, 0.35)
    };
    let me_tip = SharedString::from(display_name.clone());
    let me_btn = div()
        .id("rail-me")
        .relative()
        .size(px(42.0))
        .mb(px(8.0))
        .rounded_full()
        .border_1()
        .border_color(me_ring)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(pal.rail_hover))
        .tooltip(move |window, cx| Tooltip::new(me_tip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            social_actions::open_person_card(
                st_me.clone(),
                api::GroupMember {
                    uid: uid_click.clone(),
                    name: name_click.clone(),
                    avatar: av_click.clone(),
                    ..Default::default()
                },
                cx,
            );
        })
        .child(render_avatar(
            store,
            &avatar,
            &display_name,
            40.0,
            false,
            pal,
            cx,
        ));

    // Tab 0: Tin nhắn (click đúp vào icon danh sách sẽ cuộn lên đầu danh sách hội thoại)
    let st0 = store.clone();
    let tab_chat = rail_nav_btn_ex(
        "rail-tab-chat",
        rail_tab_label(0, lang),
        IconKind::Chat,
        20.0,
        13.0,
        current_tab == 0 && !cloud_active,
        false,
        format_badge(total_unread),
        false,
        badge_bg,
        pal,
        move |_, cx| {
            static LAST_CLICK: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
            let now = Instant::now();
            let is_double = LAST_CLICK
                .get_or_init(|| Mutex::new(None))
                .lock()
                .ok()
                .map(|mut guard| {
                    let hit = guard
                        .as_ref()
                        .is_some_and(|prev| now.duration_since(*prev) <= Duration::from_millis(450));
                    if hit {
                        *guard = None;
                    } else {
                        *guard = Some(now);
                    }
                    hit
                })
                .unwrap_or(false);
            st0.update(cx, |s, cx| {
                let was_chat = s.rail_tab == 0;
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 0;
                s.mobile_avatar_menu = false;
                if was_chat && is_double {
                    s.stranger_filter = false;
                    cx.emit(AppEvent::ScrollSidebarTop);
                }
                cx.notify();
            });
        },
    );

    // Tab 1: Bạn bè
    let st1 = store.clone();
    let tab_contacts = rail_nav_btn(
        "rail-tab-contacts",
        rail_tab_label(1, lang),
        IconKind::UserPlus,
        20.0,
        13.0,
        current_tab == 1,
        false,
        None,
        false,
        pal,
        move |_, cx| {
            st1.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 1;
                s.mobile_avatar_menu = false;
                cx.notify();
            });
            social_actions::load_contacts_now(st1.clone(), cx);
            social_actions::load_friend_requests_now(st1.clone(), cx);
        },
    );

    // Tab 2: Thông báo
    let st2 = store.clone();
    let tab_notifs = rail_nav_btn_ex(
        "rail-tab-notifs",
        rail_tab_label(2, lang),
        IconKind::Bell,
        20.0,
        13.0,
        current_tab == 2,
        false,
        format_badge(unseen_notifs),
        false,
        badge_bg,
        pal,
        move |_, cx| {
            st2.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 2;
                s.mobile_avatar_menu = false;
                cx.notify();
            });
            social_actions::load_notifications_now(st2.clone(), cx);
        },
    );

    // Tab 4: Tin nhắn thu hồi & Thùng rác
    let st4 = store.clone();
    let tab_trash = rail_nav_btn(
        "rail-tab-trash",
        rail_tab_label(4, lang),
        IconKind::History,
        20.0,
        13.0,
        current_tab == 4,
        false,
        format_badge(trash_count),
        true,
        pal,
        move |_, cx| {
            st4.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 4;
                s.mobile_avatar_menu = false;
                cx.notify();
            });
            chat_actions::refresh_hidden_msgs_now(st4.clone(), cx);
        },
    );

    // Flat Cloud shortcut above Settings, same size as the nav tabs.
    let st_cloud = store.clone();
    let btn_cloud = rail_nav_btn(
        "rail-btn-my-documents",
        t(lang, "Tài liệu của tôi", "My Documents"),
        IconKind::Cloud,
        20.0,
        13.0,
        cloud_active,
        false,
        None,
        false,
        pal,
        move |_, cx| match chat_actions::resolve_cloud_id(st_cloud.read(cx)) {
            Some(cid) => {
                st_cloud.update(cx, |s, cx| {
                    s.chat_menu = false;
                    s.show_info = false;
                    s.rail_tab = 0;
                    s.mobile_avatar_menu = false;
                    cx.notify();
                });
                chat_actions::select_thread(st_cloud.clone(), cid, cx);
            }
            None => st_cloud.update(cx, |s, cx| {
                let lang = s.lang();
                s.show_toast(
                    t(
                        lang,
                        "Chưa tìm thấy hội thoại Cloud / My Documents",
                        "Cloud / My Documents chat not found",
                    ),
                    true,
                    cx,
                );
            }),
        },
    );

    // Dưới cùng: nút Thiết lập Zalux (42×42 bo 11px)
    // Khi có phiên bản mới: hiện chấm tròn tinh tế 8px góc trên-phải (viền cắt trùng nền rail),
    // bấm vào sẽ nhảy thẳng tới tab Hệ thống để cập nhật ngay.
    let st_settings = store.clone();
    let settings_tooltip: SharedString = match update_version.as_deref() {
        Some(ver) if has_update_notice => {
            if lang.is_en() {
                format!("Settings · Update v{ver} available").into()
            } else {
                format!("Thiết lập · Có bản cập nhật v{ver}").into()
            }
        }
        _ => t(lang, "Thiết lập", "Settings").into(),
    };
    let light_ink_rgb = pal.rail_ink_rgb;
    let (set_bg, set_border, set_icon_color, set_hover_bg) = if settings_open {
        (
            if pal.is_dark {
                pal.accent_soft
            } else {
                pal.rail_active
            },
            if pal.is_dark {
                hexa(pal.accent_rgb, 0.48)
            } else {
                hexa(light_ink_rgb, 0.34)
            },
            if pal.is_dark {
                pal.accent_fg
            } else {
                pal.rail_ink
            },
            if pal.is_dark {
                hexa(pal.accent_rgb, 0.24)
            } else {
                pal.rail_active
            },
        )
    } else {
        (
            if pal.is_dark {
                hexa(pal.accent_rgb, 0.09)
            } else {
                hexa(light_ink_rgb, 0.14)
            },
            if pal.is_dark {
                hexa(pal.accent_rgb, 0.20)
            } else {
                hexa(light_ink_rgb, 0.24)
            },
            if pal.is_dark {
                pal.accent_fg
            } else {
                pal.rail_ink
            },
            if pal.is_dark {
                hexa(pal.accent_rgb, 0.22)
            } else {
                hexa(light_ink_rgb, 0.22)
            },
        )
    };
    let mut btn_settings = div()
        .id("rail-btn-settings")
        .relative()
        .size(px(42.0))
        .rounded(px(11.0))
        .bg(set_bg)
        .border_1()
        .border_color(set_border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(set_hover_bg))
        .tooltip(move |window, cx| Tooltip::new(settings_tooltip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            st_settings.update(cx, |s, cx| {
                s.close_popovers();
                if s.update_state.has_update_notice() {
                    s.settings_target_tab = Some(4);
                } else {
                    s.settings_target_tab = None;
                }
                s.settings_open = true;
                cx.notify();
            });
        })
        .child(icon(IconKind::Settings, 19.0, set_icon_color));

    if has_update_notice {
        let dot_color = if update_ready {
            pal.green
        } else if pal.is_dark {
            pal.accent
        } else {
            hex(0x34d399)
        };
        btn_settings = btn_settings.child(
            div()
                .absolute()
                .top(px(5.0))
                .right(px(5.0))
                .size(px(9.0))
                .rounded_full()
                .bg(dot_color)
                .border_2()
                .border_color(pal.rail),
        );
    }

    let _ = rail_tab_label(current_tab, lang);

    if let Some(anim) = bottom_bar {
        const ARCH_W: f32 = 34.0;
        const ARCH_H: f32 = 4.5;
        let vw = f32::from(window.viewport_size().width);
        let slot_w = ((vw - 32.0 - 16.0 - 2.0) / 5.0).max(40.0);
        let arch_x = move |i: usize| 8.0 + slot_w * (i as f32 + 0.5) - ARCH_W / 2.0;
        let (from_x, to_x) = (arch_x(anim.prev), arch_x(anim.cur));
        let (dock_bg, dock_line) = (pal.rail, pal.line_soft);

        // Vòm notch mềm ở mép trên capsule, trượt lò xo (overshoot) tới tab đang chọn.
        let arch = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
                let base = ARCH_H + 0.5;
                let curve = |pb: &mut PathBuilder| {
                    pb.move_to(pt(0.0, base));
                    pb.cubic_bezier_to(pt(ARCH_W / 2.0, 0.0), pt(ARCH_W * 0.30, base), pt(ARCH_W * 0.20, 0.0));
                    pb.cubic_bezier_to(pt(ARCH_W, base), pt(ARCH_W * 0.80, 0.0), pt(ARCH_W * 0.70, base));
                };
                let mut fill = PathBuilder::fill();
                curve(&mut fill);
                fill.line_to(pt(ARCH_W, base + 2.5));
                fill.line_to(pt(0.0, base + 2.5));
                fill.close();
                if let Ok(path) = fill.build() {
                    window.paint_path(path, dock_bg);
                }
                let mut line = PathBuilder::stroke(px(1.0));
                curve(&mut line);
                if let Ok(path) = line.build() {
                    window.paint_path(path, dock_line);
                }
            },
        )
        .absolute()
        .top(px(-ARCH_H - 1.0))
        .left(px(from_x))
        .w(px(ARCH_W))
        .h(px(ARCH_H + 3.5))
        .with_animation(
            ("dock-arch", anim.gen),
            Animation::new(Duration::from_millis(300)).with_easing(ease_out_back),
            move |el, t| el.left(px(from_x + (to_x - from_x) * t)),
        );

        let slot = move |child: AnyElement| {
            div()
                .w(px(slot_w))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .child(child)
        };

        // Avatar cá nhân: bấm mở popup nhỏ phía trên (Thông tin cá nhân / Cài đặt).
        let st_av = store.clone();
        let avatar_btn = div()
            .id("dock-avatar")
            .size(px(36.0))
            .rounded_full()
            .border_1()
            .border_color(if avatar_menu_open { pal.accent_border } else { hexa(pal.rail_ink_rgb, 0.0) })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(pal.rail_hover))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                st_av.update(cx, |s, cx| {
                    s.mobile_avatar_menu = !s.mobile_avatar_menu;
                    cx.notify();
                });
            })
            .child(render_avatar(store, &avatar, &display_name, 30.0, false, pal, cx))
            .into_any_element();

        let mut wrapper = div()
            .id("mobile-bottom-nav")
            .relative()
            .w_full()
            .flex_shrink_0()
            .px(px(16.0))
            .pt(px(ARCH_H + 2.0))
            .pb(px(6.0))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(45.0))
                    .px(px(8.0))
                    .rounded_full()
                    .bg(dock_bg)
                    .border_1()
                    .border_color(dock_line)
                    .shadow_md()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(arch)
                    .child(slot(tab_chat))
                    .child(slot(tab_contacts))
                    .child(slot(tab_trash))
                    .child(slot(tab_notifs))
                    .child(slot(avatar_btn)),
            );

        if avatar_menu_open {
            let item = |id: &'static str, kind: IconKind, label: &'static str, on_click: Box<dyn Fn(&mut App)>| {
                div()
                    .id(id)
                    .px(px(12.0))
                    .py(px(9.0))
                    .rounded(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_size(px(13.5))
                    .text_color(pal.text)
                    .cursor_pointer()
                    .hover(move |s| s.bg(pal.hover_subtle))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        on_click(cx);
                    })
                    .child(icon(kind, 17.0, pal.muted))
                    .child(label)
            };
            let (st_p, st_s) = (store.clone(), store.clone());
            let (uid_p, name_p, av_p) = (my_uid_dock.clone(), me_name_dock.clone(), avatar.clone());
            wrapper = wrapper.child(
                div()
                    .id("dock-avatar-menu")
                    .absolute()
                    .right(px(16.0))
                    .bottom(px(6.0 + 45.0 + 8.0))
                    .p(px(6.0))
                    .rounded(px(14.0))
                    .bg(pal.bg2)
                    .border_1()
                    .border_color(pal.border_strong)
                    .shadow_md()
                    .occlude()
                    .child(item(
                        "dock-menu-profile",
                        IconKind::Users,
                        t(lang, "Thông tin cá nhân", "My profile"),
                        Box::new(move |cx| {
                            st_p.update(cx, |s, cx| {
                                s.mobile_avatar_menu = false;
                                cx.notify();
                            });
                            social_actions::open_person_card(
                                st_p.clone(),
                                api::GroupMember {
                                    uid: uid_p.clone(),
                                    name: name_p.clone(),
                                    avatar: av_p.clone(),
                                    ..Default::default()
                                },
                                cx,
                            );
                        }),
                    ))
                    .child(item(
                        "dock-menu-settings",
                        IconKind::Settings,
                        t(lang, "Cài đặt", "Settings"),
                        Box::new(move |cx| {
                            st_s.update(cx, |s, cx| {
                                s.close_popovers();
                                s.mobile_avatar_menu = false;
                                s.settings_target_tab = if s.update_state.has_update_notice() { Some(4) } else { None };
                                s.settings_open = true;
                                cx.notify();
                            });
                        }),
                    )),
            );
        }
        return wrapper.into_any_element();
    }

    div()
        .id("main-rail")
        .w(px(64.0))
        .h_full()
        .flex_shrink_0()
        .bg(pal.rail)
        .border_r_1()
        .border_color(pal.line_soft)
        .flex()
        .flex_col()
        .items_center()
        .py(px(12.0))
        .gap(px(5.0))
        .child(me_btn)
        .child(tab_chat)
        .child(tab_contacts)
        .child(tab_notifs)
        .child(tab_trash)
        .child(div().flex_1())
        .child(btn_cloud)
        .child(btn_settings)
        .into_any_element()
}
