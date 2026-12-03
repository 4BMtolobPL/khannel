//! InputBar: 잠금 토글 + 메시지 입력 + Send 버튼.
//!
//! Svelte `+page.svelte`의 `<section>` 입력 영역 포팅. Phase 2의 키 네이밍 기반
//! 간이 composer를 IME를 지원하는 gpui-kit `Input`으로 교체했다.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Disableable, Icon};
use gpui_kit::{
    App, ClickEvent, Context, Entity, Focusable, IntoElement, ParentElement, Render, Styled,
    Window, div, px,
};

use crate::assets::{ICON_LOCK, ICON_LOCK_OPEN};
use crate::model::IrcModel;
use crate::theme::Theme;
use crate::ui::input::{new_input, on_submit, set_text, text_field};

fn placeholder(locked: bool) -> &'static str {
    if locked {
        "Channel is locked"
    } else {
        "Type a message"
    }
}

pub struct InputBar {
    model: Entity<IrcModel>,
    input: Entity<InputState>,
    /// 플레이스홀더에 반영한 잠금 상태
    locked: bool,
}

impl InputBar {
    pub fn new(model: Entity<IrcModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 창을 다시 열었을 때 이미 잠긴 채널일 수 있다
        let locked = model.read(cx).is_locked();
        let input = new_input(placeholder(locked), window, cx);

        // Enter 제출 → 메시지 전송 + 입력 클리어 (Svelte sendMessage)
        on_submit(&input, window, cx, Self::send);

        // 잠금 상태 → 플레이스홀더 갱신 (비활성화는 render에서)
        cx.observe_in(&model, window, |this, model, window, cx| {
            let locked = model.read(cx).is_locked();
            if this.locked != locked {
                this.locked = locked;
                this.input.update(cx, |input, cx| {
                    input.set_placeholder(placeholder(locked), window, cx)
                });
            }
            cx.notify();
        })
        .detach();

        Self {
            model,
            input,
            locked,
        }
    }

    /// composer 입력창 포커스 핸들 (ChatApp의 자동 포커스용)
    pub fn input_focus_handle(&self, cx: &App) -> gpui_kit::FocusHandle {
        self.input.focus_handle(cx)
    }

    /// 입력창이 포커스 중인지 (ChatApp 자동 포커스 판단용)
    pub fn input_focused(&self, window: &Window, cx: &App) -> bool {
        self.input.focus_handle(cx).is_focused(window)
    }

    /// Enter/Send 버튼: 입력창의 현재 텍스트로 전송한다.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value();
        if text.trim().is_empty() {
            return;
        }
        self.model.update(cx, |m, cx| m.send_message(&text, cx));
        set_text(&self.input, "", window, cx);
    }

    fn toggle_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.toggle_lock(cx));
        // Svelte toggleLock이 msgInput을 클리어하는 것과 동일.
        set_text(&self.input, "", window, cx);
    }
}

impl Render for InputBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let is_locked = self.model.read(cx).is_locked();

        // Svelte: border-t p-3 + form flex gap-2
        div()
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.panel)
            .p(px(8.))
            .child(
                div()
                    .flex()
                    .gap_x(px(6.))
                    .child(
                        // 버튼 높이는 입력 상자에 맞춰 늘어난다 (h_auto + flex stretch)
                        Button::new("lock")
                            .ghost()
                            .tab_stop(false)
                            .cursor_pointer()
                            .h_auto()
                            .icon(
                                Icon::empty()
                                    .path(if is_locked { ICON_LOCK } else { ICON_LOCK_OPEN })
                                    .text_color(if is_locked {
                                        theme.text_main
                                    } else {
                                        theme.text_subtle
                                    }),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.toggle_lock(window, cx)
                            })),
                    )
                    .child(
                        // 잠금(Svelte `disabled`): 글을 흐리게
                        text_field(&self.input, is_locked, window, cx)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(
                        Button::new("send")
                            .primary()
                            .label("Send")
                            .disabled(is_locked)
                            .tab_stop(false)
                            .cursor_pointer()
                            .h_auto()
                            .px(px(16.))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.send(window, cx)
                            })),
                    ),
            )
    }
}
