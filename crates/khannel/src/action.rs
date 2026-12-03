//! GPUI Actions (docs/MIGRATION.md 목표 구조의 `action.rs`).
//!
//! Phase 2에서는 종료 흐름용 `Quit` 액션만 정의.

use gpui_kit::actions;

actions!(khannel, [Quit]);

// 모달/컨텍스트 메뉴의 Esc 닫기 액션 (Phase 4 패리티 수정 — Svelte `<dialog>`의 Esc 대체)
actions!(khannel, [Dismiss]);
