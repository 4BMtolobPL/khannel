//! 모달 공통 프레임.
//!
//! Svelte 모달들의 `fixed inset-0 z-50 flex items-center justify-center bg-black/30`
//! 오버레이를 GPUI `deferred`로 구현한다.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{FocusTrapElement, Icon, Sizable};
use gpui_kit::{
    App, ClickEvent, Div, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Window, deferred, div, px,
};

use crate::action::Dismiss;
use crate::assets::ICON_X;
use crate::theme::Theme;

/// 모달 닫힘 이벤트. 각 모달은 `EventEmitter<DismissEvent>`를 구현하고,
/// 상위(ChatApp)가 이를 받아 모달을 숨긴다.
#[derive(Debug)]
pub struct DismissEvent;

/// 전체 화면 스크림 + 중앙 정렬 패널. `deferred`로 최상단에 렌더링된다.
///
/// `on_dismiss`: 모달 입력이 포커스된 상태에서 `Dismiss`(Esc) 액션이 버블링되면 호출된다.
/// (액션 디스패치는 포커스 경로만 따르므로, 모달 입력 → overlay 체인을 탄다.
/// deferred는 `defer_draw` 시점에 `parent_node`를 캡처하므로 서브트리의
/// dispatch 조상 관계는 유지된다. → Svelte 네이티브 `<dialog>`의 Esc 대체)
pub fn modal_overlay(
    panel: impl IntoElement,
    theme: Theme,
    on_dismiss: impl Fn(&Dismiss, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    deferred(
        div()
            .absolute()
            .size_full()
            .bg(theme.overlay_scrim) // black/30
            .flex()
            .items_center()
            .justify_center()
            .on_action(on_dismiss)
            // 스크림 아래의 인터랙션 차단 (Svelte: 스크림이 pointer-events로 뒤를 가리는 것과
            // 동일). occlude 없이는 gpui가 겹친 하위 hitbox도 hovered로 판정해 뒤쪽 요소가
            // 클릭/hover/스크롤 휠을 받는다. 패널 자식은 스크림보다 위(z)에서 hit test되므로
            // 모달 내 조작은 영향받지 않는다.
            .occlude()
            .child(panel),
    )
}

/// 모달 패널. Svelte: `w-full max-w-{size} rounded-xl bg-white p-6 shadow-lg`
///
/// Tab 이동은 `focus`(패널) 안에서만 돈다 — 뒤쪽 composer로 빠져나가지 않게.
pub fn modal_panel(
    max_width: gpui_kit::Pixels,
    padding: gpui_kit::Pixels,
    focus: &FocusHandle,
    theme: Theme,
) -> impl ParentElement + InteractiveElement + IntoElement + use<> {
    div()
        .id("modal-panel")
        .w_full()
        .max_w(max_width)
        .rounded(px(12.))
        .bg(theme.panel)
        .p(padding)
        .shadow_lg()
        .focus_trap("modal-panel-trap", focus)
}

/// 모달 헤더: 제목 + X 닫기 버튼 (Svelte ServerModal 헤더와 동일 배치)
pub fn modal_header(
    title: impl Into<SharedString>,
    theme: Theme,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .mb(px(16.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_lg()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(title.into()),
        )
        .child(
            Button::new("modal-close")
                .ghost()
                .xsmall()
                .cursor_pointer()
                .icon(Icon::empty().path(ICON_X).text_color(theme.text_subtle))
                .on_click(on_close),
        )
}

/// 모달 아래쪽 버튼 줄 (오른쪽 정렬)
pub fn modal_actions(cancel: Button, confirm: Button) -> Div {
    div()
        .flex()
        .justify_end()
        .gap_x(px(8.))
        .pt(px(12.))
        .child(cancel)
        .child(confirm)
}

/// 모달 버튼. 종류(`primary`/`danger`/`ghost`)와 `on_click`은 호출하는 쪽에서 정한다.
pub fn modal_button(id: &'static str, label: &'static str) -> Button {
    Button::new(id).label(label).cursor_pointer().px(px(12.))
}

/// 폼 입력 라벨 (Svelte: `block text-sm font-medium mb-1`)
pub fn field_label(label: &str, theme: Theme) -> Div {
    div()
        .text_sm()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .mb(px(4.))
        .text_color(theme.text_main)
        .child(label.to_string())
}

/// 에러 문구 (Svelte: `text-sm text-red-500`)
pub fn error_text(text: &str, theme: Theme) -> Div {
    div()
        .text_sm()
        .text_color(theme.error_text)
        .child(text.to_string())
}
