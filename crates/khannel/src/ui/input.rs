//! 앱 공통 한 줄 입력창: gpui-kit `Input`에 앱의 모양과 제출/붙여넣기 규칙을 입힌다.

use gpui_kit::component::input::{Enter, Input, InputEvent, InputState};
use gpui_kit::{
    App, Context, Div, Entity, EntityInputHandler, Focusable, InteractiveElement, ParentElement,
    Styled, Window, div, prelude::*, px,
};

use crate::theme::Theme;

/// 입력창 높이 (글 한 줄 + 여백 + 테두리)
pub const INPUT_HEIGHT: gpui_kit::Pixels = px(41.);

/// 입력 상태를 만든다. 우클릭 편집 메뉴는 띄우지 않는다.
pub fn new_input<V>(
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<InputState> {
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(placeholder)
            .context_menu(false)
    })
}

/// 내용을 통째로 바꾼다 (실행 취소 기록도 지운다).
pub fn set_text(input: &Entity<InputState>, text: &'static str, window: &mut Window, cx: &mut App) {
    input.update(cx, |input, cx| input.set_value(text, window, cx));
}

/// Enter 제출을 구독한다. (IME 조합 중의 Enter는 [`text_field`]가 막는다)
pub fn on_submit<V: 'static>(
    input: &Entity<InputState>,
    window: &Window,
    cx: &mut Context<V>,
    submit: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) {
    cx.subscribe_in(
        input,
        window,
        move |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                submit(this, window, cx);
            }
        },
    )
    .detach();
}

/// 입력창 엘리먼트. 포커스는 테두리 색으로만 나타내고, `disabled`면 흐리게 그린다.
pub fn text_field(input: &Entity<InputState>, disabled: bool, window: &Window, cx: &App) -> Div {
    let theme = Theme::current(cx);
    let focused = input.focus_handle(cx).is_focused(window);
    let enter_state = input.clone();
    let paste_state = input.clone();
    let field = Input::new(input)
        .disabled(disabled)
        .focus_bordered(false)
        .min_h(INPUT_HEIGHT)
        .px(px(12.))
        .rounded(px(6.))
        .text_sm()
        .bg(theme.bg_input)
        .border_color(if focused {
            theme.focus_ring
        } else {
            theme.border
        })
        .when(disabled, |field| field.opacity(0.5))
        // 줄바꿈이 있는 붙여넣기는 공백으로 잇는다. (gpui-kit 기본 동작은 줄바꿈을 지워 앞뒤 단어가 붙는다)
        .on_paste(move |clipboard, window, cx| {
            let Some(text) = clipboard.text().filter(|t| t.contains(['\r', '\n'])) else {
                return false;
            };
            paste_state.update(cx, |input, cx| input.replace(join_lines(&text), window, cx));
            true
        });

    div()
        // IME 조합(한글) 중의 Enter는 제출하지 않는다. gpui-kit은 조합 중에도 `PressEnter`를 보내고,
        // 구독이 실행될 때는 조합 상태가 이미 풀려 있으므로 입력창에 닿기 전에 막는다.
        .capture_action(move |_: &Enter, window, cx| {
            let composing = enter_state.update(cx, |input, cx| {
                input.marked_text_range(window, cx).is_some()
            });
            if composing {
                cx.stop_propagation();
            }
        })
        // 제출한 Enter는 여기서 끝낸다 — 더 퍼지면 줄바꿈 입력으로 이어져 선택한 글이 지워진다.
        .on_action(|_: &Enter, _, _| {})
        .child(field)
}

/// 줄바꿈(CRLF/CR/LF)을 공백으로 바꾼다.
fn join_lines(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::component::{FocusTrapElement, Root};
    use gpui_kit::{
        ClipboardItem, FocusHandle, IntoElement, Render, TestAppContext, VisualTestContext,
    };

    /// 뒤쪽 입력창 하나와, 포커스를 가둔 모달 속 입력창 둘
    struct Host {
        back: Entity<InputState>,
        first: Entity<InputState>,
        second: Entity<InputState>,
        trap: FocusHandle,
        disabled: bool,
        submitted: Vec<String>,
    }

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(text_field(&self.back, false, window, cx))
                .child(
                    div()
                        .id("panel")
                        .child(text_field(&self.first, self.disabled, window, cx))
                        .child(text_field(&self.second, false, window, cx))
                        .focus_trap("trap", &self.trap),
                )
        }
    }

    /// `first`에 포커스를 둔 창을 띄운다.
    fn host(cx: &mut TestAppContext) -> (Entity<Host>, &mut VisualTestContext) {
        cx.update(gpui_kit::init);
        let mut host = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| {
                let first = new_input("", window, cx);
                on_submit(&first, window, cx, |this: &mut Host, _, cx| {
                    let text = this.first.read(cx).value().to_string();
                    this.submitted.push(text);
                });
                Host {
                    back: new_input("", window, cx),
                    first,
                    second: new_input("", window, cx),
                    trap: cx.focus_handle(),
                    disabled: false,
                    submitted: Vec::new(),
                }
            });
            host = Some(view.clone());
            Root::new(view, window, cx)
        });
        let host = host.unwrap();
        cx.update(|window, cx| {
            let focus = host.read(cx).first.focus_handle(cx);
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        (host, cx)
    }

    fn submitted(host: &Entity<Host>, cx: &mut VisualTestContext) -> Vec<String> {
        cx.run_until_parked();
        host.read_with(cx, |host, _| host.submitted.clone())
    }

    fn value(host: &Entity<Host>, cx: &mut VisualTestContext) -> String {
        host.read_with(cx, |host, cx| host.first.read(cx).value().to_string())
    }

    /// macOS는 cmd, 그 외는 ctrl 조합
    fn press_shortcut(key: &str, cx: &mut VisualTestContext) {
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        cx.simulate_keystrokes(&format!("{modifier}-{key}"));
    }

    #[gpui_kit::test]
    fn enter_submits_once(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        cx.simulate_input("hello");
        cx.simulate_keystrokes("enter");
        assert_eq!(submitted(&host, cx), ["hello"]);
    }

    #[gpui_kit::test]
    fn enter_while_composing_does_not_submit(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        let input = host.read_with(cx, |host, _| host.first.clone());
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "하", None, window, cx)
            })
        });
        cx.simulate_keystrokes("enter");
        assert!(submitted(&host, cx).is_empty());

        // 조합이 확정되면 제출된다
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "한", window, cx)
            })
        });
        cx.simulate_keystrokes("enter");
        assert_eq!(submitted(&host, cx), ["한"]);
    }

    #[gpui_kit::test]
    fn enter_keeps_selected_text(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        cx.simulate_input("hello");
        press_shortcut("a", cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(submitted(&host, cx), ["hello"]);
        assert_eq!(value(&host, cx), "hello");
    }

    #[gpui_kit::test]
    fn pasted_line_breaks_become_spaces(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        cx.write_to_clipboard(ClipboardItem::new_string("a\r\nb\nc".into()));
        press_shortcut("v", cx);
        assert_eq!(value(&host, cx), "a b c");
    }

    #[gpui_kit::test]
    fn disabled_input_ignores_typing_and_enter(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        host.update(cx, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_input("x");
        cx.simulate_keystrokes("enter");
        assert!(submitted(&host, cx).is_empty());
        assert_eq!(value(&host, cx), "");
    }

    #[gpui_kit::test]
    fn tab_stays_inside_the_trap(cx: &mut TestAppContext) {
        let (host, cx) = host(cx);
        let focused = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, cx| {
                let host = host.read(cx);
                [&host.back, &host.first, &host.second]
                    .map(|input| input.focus_handle(cx).is_focused(window))
            })
        };
        assert_eq!(focused(cx), [false, true, false]);
        cx.simulate_keystrokes("tab");
        assert_eq!(focused(cx), [false, false, true]);
        cx.simulate_keystrokes("tab");
        assert_eq!(focused(cx), [false, true, false]);
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(focused(cx), [false, false, true]);
    }

    #[test]
    fn line_breaks_become_spaces() {
        assert_eq!(join_lines("a\r\nb\rc\nd"), "a b c d");
        assert_eq!(join_lines("가\n나"), "가 나");
    }
}
