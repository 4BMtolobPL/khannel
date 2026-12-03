//! ChannelJoinModal: 채널 입장 폼 (# 채널명 검증).
//!
//! Svelte `ChannelJoinModal.svelte`의 포팅.

use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    ParentElement, Render, Styled, Window, div, px,
};

use crate::action::Dismiss;
use crate::model::IrcModel;
use crate::overlay::modal::{
    DismissEvent, error_text, modal_actions, modal_button, modal_overlay, modal_panel,
};
use crate::theme::Theme;
use crate::ui::input::{new_input, on_submit, set_text, text_field};

pub struct ChannelJoinModal {
    model: Entity<IrcModel>,
    name: Entity<InputState>,
    error: Option<String>,
    /// Tab 이동을 모달 안에 가두는 패널 포커스
    focus: FocusHandle,
}

impl EventEmitter<DismissEvent> for ChannelJoinModal {}

impl ChannelJoinModal {
    pub fn new(model: Entity<IrcModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = new_input("#channel", window, cx);

        on_submit(&name, window, cx, Self::submit);

        cx.observe(&model, |_, _, cx| cx.notify()).detach();

        Self {
            model,
            name,
            error: None,
            focus: cx.focus_handle(),
        }
    }

    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        set_text(&self.name, "", window, cx);
        self.error = None;
        cx.notify();
    }

    pub fn focus_first(&self, window: &mut Window, cx: &mut App) {
        let focus = self.name.focus_handle(cx);
        window.focus(&focus, cx);
    }

    fn validate(&self, name: &str) -> Option<&'static str> {
        // Svelte validate()와 동일 규칙
        if name.is_empty() {
            Some("채널 이름을 입력하세요")
        } else if !name.starts_with('#') {
            Some("#으로 시작해야 합니다")
        } else {
            None
        }
    }

    fn submit(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();

        if let Some(error) = self.validate(&name) {
            self.error = Some(error.to_string());
            cx.notify();
            return;
        }

        let server_id = self.model.read(cx).current_server_id().copied();
        let Some(server_id) = server_id else { return };

        // 실패(예: 서버 미연결) 시 모달을 유지하고 사유를 표시
        match self
            .model
            .update(cx, |m, cx| m.join_channel(server_id, &name, cx))
        {
            Ok(()) => cx.emit(DismissEvent),
            Err(e) => {
                self.error = Some(format!("채널 입장 실패: {e}"));
                cx.notify();
            }
        }
    }

    fn cancel(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(DismissEvent);
    }
}

impl Render for ChannelJoinModal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);

        let panel = modal_panel(px(384.), px(20.), &self.focus, theme) // max-w-sm p-5
            .child(
                // Svelte: header mb-4 text-lg font-semibold
                div()
                    .mb(px(16.))
                    .text_lg()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child("채널 추가"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_y(px(12.)) // space-y-3
                    .child(text_field(&self.name, false, window, cx))
                    .children(self.error.as_deref().map(|text| error_text(text, theme)))
                    .child(modal_actions(
                        modal_button("cancel", "취소").ghost().on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| this.cancel(window, cx)),
                        ),
                        modal_button("submit", "추가").primary().on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx)),
                        ),
                    )),
            );

        modal_overlay(
            panel,
            theme,
            cx.listener(|this, _: &Dismiss, window, cx| this.cancel(window, cx)),
        )
    }
}
