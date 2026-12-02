//! UI 색상 팔레트 — **One Light (라이트) / One Dark (다크)**.
//!
//! 기존 Tailwind neutral/sky 매핑을 Atom Color Scheme 기본 팔레트로 교체했다:
//! - 라이트: One Light (`#fafafa`, text `#282c34`, accent blue `#4078f2` ...)
//! - 다크:   One Dark  (`#282c34`, text `#abb2bf`, accent blue `#61afef` ...)
//!
//! 반투명 색상 규칙: 배경/서페이스는 기본 **CC**(80%), 겹치는 인터랙션 표면
//! (hover/선택/hover 배경/스크림)는 **80**(50%). border·텍스트·작은 요소
//! (badge·상태 점·focus ring)는 투명도 없이 불투명.
//!
//! 색의 출처는 gpui-kit 테마 파일 `assets/themes/khannel.json`이다. gpui-kit 컴포넌트는 이 테마를 바로 쓰고,
//! 앱 UI는 [`Theme::current`]로 같은 색을 읽는다. gpui-kit에 대응하는 토큰이 없는 색만 여기서 정한다.
//! 라이트/다크는 시스템 설정을 따른다([`follow_system`]).

use std::rc::Rc;

use gpui_kit::component::{ActiveTheme, Theme as KitTheme, ThemeConfig, ThemeSet};
use gpui_kit::{App, Hsla, Rgba, Window, rgb, rgba};

const THEME_SET: &str = include_str!("../assets/themes/khannel.json");

/// khannel 테마를 gpui-kit에 등록한다. `gpui_kit::init` 다음, 창을 열기 전에 1회 부른다.
/// 색은 창을 열 때 [`follow_system`]이 적용한다.
pub fn init(cx: &mut App) {
    let theme = KitTheme::global_mut(cx);
    for config in theme_configs() {
        if config.mode.is_dark() {
            theme.dark_theme = config;
        } else {
            theme.light_theme = config;
        }
    }
}

/// 테마를 시스템 라이트/다크에 맞추고, 이 창이 열려 있는 동안 바뀌면 따라간다.
pub fn follow_system(window: &mut Window, cx: &mut App) {
    KitTheme::sync_system_appearance(Some(window), cx);
    window
        .observe_window_appearance(|window, cx| {
            KitTheme::sync_system_appearance(Some(window), cx);
        })
        .detach();
}

fn theme_configs() -> Vec<Rc<ThemeConfig>> {
    serde_json::from_str::<ThemeSet>(THEME_SET)
        .expect("khannel.json theme parse failed")
        .themes
        .into_iter()
        .map(Rc::new)
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    // ── 배경 ──
    /// 메인 영역
    pub bg_main: Rgba,
    /// 텍스트 입력 상자
    pub bg_input: Rgba,
    /// 모달 패널
    pub panel: Rgba,
    // ── 보더 ──
    /// 주요 경계선
    pub border: Rgba,
    /// 옅은 구분선 (사이드바 섹션 구분선, island 테두리 등)
    pub border_subtle: Rgba,
    // ── 텍스트 ──
    pub text_main: Rgba,
    pub text_subtle: Rgba,
    /// 시스템 메시지/라벨 (양쪽 모드 동일)
    pub text_system: Rgba,
    // ── 인터랙션 ──
    pub hover: Rgba,
    // ── 액센트 ──
    pub accent: Rgba,
    pub accent_hover: Rgba,
    /// 닉네임 강조 텍스트
    pub accent_text: Rgba,
    /// 컨텍스트 메뉴 accent hover 배경
    pub accent_hover_bg: Rgba,
    /// 입력 포커스 링
    pub focus_ring: Rgba,
    // ── 배지/에러 ──
    pub badge_bg: Rgba,
    pub badge_text: Rgba,
    /// 액센트/위험 배경 위의 텍스트 (흰색)
    pub text_inverse: Rgba,
    /// 에러 텍스트 (양쪽 모드 동일)
    pub error_text: Rgba,
    /// 컨텍스트 메뉴 danger hover 배경
    pub danger_hover_bg: Rgba,
    /// 컨텍스트 메뉴 danger hover 텍스트
    pub danger_text: Rgba,
    // ── 상태 점 ──
    pub status_connected: Rgba,
    pub status_connecting: Rgba,
    pub status_disconnected: Rgba,
    // ── 오버레이 ──
    /// 모달 배경 스크림 (black/30)
    pub overlay_scrim: Rgba,
    /// 컨텍스트 메뉴 배경
    pub menu_bg: Rgba,
    /// 컨텍스트 메뉴 일반 hover 배경
    pub menu_hover: Rgba,
    /// 다크 모드 여부 — [`Theme::wash`] 톤 결정용
    pub is_dark: bool,
}

impl Theme {
    /// zeron `theme::wash`: 표면 위에 덧씌우는 반투명 톤. 다크는 밝은 회색, 라이트는 어두운 회색을
    /// `alpha`로 얹는다. 사이드바 톤(5%), 행 hover/선택(7%/11%) 등 "유리 위 얇은 막" 표현에 쓴다.
    pub fn wash(&self, alpha: f32) -> Rgba {
        let l = if self.is_dark { 0.92 } else { 0.10 };
        Rgba {
            r: l,
            g: l,
            b: l,
            a: alpha,
        }
    }

    /// 사이드바 열 배경 (zeron sidebar tone: wash 5%)
    pub fn sidebar_tone(&self) -> Rgba {
        self.wash(0.05)
    }

    /// 사이드바 행 선택 배경 (zeron `glass_selected_bg`: 다크 11% / 라이트 6%)
    pub fn row_selected(&self) -> Rgba {
        self.wash(if self.is_dark { 0.11 } else { 0.06 })
    }

    /// 사이드바 행/창 컨트롤 버튼 hover 배경 — 선택보다 한 단계 옅게
    pub fn row_hover(&self) -> Rgba {
        self.wash(if self.is_dark { 0.07 } else { 0.04 })
    }

    /// 좌상단 창 컨트롤 island 배경 (떠 있는 표면 — 메뉴와 같은 톤)
    pub fn island_bg(&self) -> Rgba {
        self.menu_bg
    }

    /// `color`의 불투명도를 `alpha`배로 (zeron `text_muted.opacity(0.5)` 등)
    pub fn fade(color: Rgba, alpha: f32) -> Rgba {
        Rgba {
            a: color.a * alpha,
            ..color
        }
    }

    /// 현재 적용된 gpui-kit 테마의 팔레트
    pub fn current(cx: &App) -> Theme {
        Self::from_kit(cx.theme())
    }

    fn from_kit(kit: &KitTheme) -> Theme {
        let is_dark = kit.is_dark();
        let color = |hsla: Hsla| Rgba::from(hsla);
        let half = |hsla: Hsla| Rgba {
            a: 128. / 255., // alpha 80
            ..Rgba::from(hsla)
        };
        let pick = |light: Rgba, dark: Rgba| if is_dark { dark } else { light };

        // gpui-kit에 대응 토큰이 없는 색
        let elevated = pick(rgba(0xffffffcc), rgba(0x2c313acc)); // 입력/패널
        let border_subtle = pick(rgb(0xe8e8e8), rgb(0x3b4048));
        let text_system = pick(rgb(0x9d9d9d), rgb(0x7f848e));

        Theme {
            bg_main: color(kit.background),
            bg_input: elevated,
            panel: elevated,
            border: color(kit.border),
            border_subtle,
            text_main: color(kit.foreground),
            text_subtle: color(kit.muted_foreground),
            text_system,
            hover: color(kit.accent),
            accent: color(kit.primary),
            accent_hover: color(kit.primary_hover),
            accent_text: color(kit.primary),
            accent_hover_bg: half(kit.primary),
            focus_ring: color(kit.ring),
            badge_bg: color(kit.danger),
            badge_text: color(kit.danger_foreground),
            text_inverse: color(kit.primary_foreground),
            error_text: color(kit.danger),
            danger_hover_bg: half(kit.danger),
            danger_text: color(kit.danger),
            status_connected: color(kit.success),
            status_connecting: color(kit.warning),
            status_disconnected: color(kit.danger),
            overlay_scrim: color(kit.overlay),
            menu_bg: color(kit.popover),
            menu_hover: color(kit.accent),
            is_dark,
        }
    }
}

/// 상태 점 색상 (connected → green, connecting/registering → yellow, else red)
pub fn status_dot_color(theme: &Theme, is_connected: bool, is_connecting: bool) -> Rgba {
    if is_connected {
        theme.status_connected
    } else if is_connecting {
        theme.status_connecting
    } else {
        theme.status_disconnected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::component::try_parse_color;

    fn palette(dark: bool) -> Theme {
        let config = theme_configs()
            .into_iter()
            .find(|config| config.mode.is_dark() == dark)
            .unwrap();
        let mut kit = KitTheme::default();
        kit.apply_config(&config);
        Theme::from_kit(&kit)
    }

    /// `0xrrggbbaa` (테마 왕복 변환의 부동소수 오차를 8비트로 반올림)
    fn hex(color: Rgba) -> u32 {
        [color.r, color.g, color.b, color.a]
            .into_iter()
            .fold(0, |acc, c| (acc << 8) | (c * 255.).round() as u32)
    }

    fn mapped(theme: &Theme) -> Vec<u32> {
        [
            theme.bg_main,
            theme.border,
            theme.text_main,
            theme.text_subtle,
            theme.hover,
            theme.accent,
            theme.accent_hover,
            theme.accent_hover_bg,
            theme.focus_ring,
            theme.badge_text,
            theme.text_inverse,
            theme.error_text,
            theme.danger_hover_bg,
            theme.status_connected,
            theme.status_connecting,
            theme.status_disconnected,
            theme.overlay_scrim,
            theme.menu_bg,
            theme.menu_hover,
        ]
        .into_iter()
        .map(hex)
        .collect()
    }

    #[test]
    fn light_palette_comes_from_the_theme_file() {
        let theme = palette(false);
        assert!(!theme.is_dark);
        assert_eq!(
            mapped(&theme),
            [
                0xfafafacc, 0xd4d4d4ff, 0x282c34ff, 0x9d9d9dff, 0xe8e8e880, 0x4078f2ff, 0x5c86e8cc,
                0x4078f280, 0x4078f2ff, 0xffffffff, 0xffffffff, 0xe45649ff, 0xe4564980, 0x50a14fff,
                0xc18401ff, 0xe45649ff, 0x00000080, 0xffffffcc, 0xe8e8e880,
            ]
        );
    }

    #[test]
    fn dark_palette_comes_from_the_theme_file() {
        let theme = palette(true);
        assert!(theme.is_dark);
        assert_eq!(
            mapped(&theme),
            [
                0x282c34cc, 0x3e4451ff, 0xabb2bfff, 0x5c6370ff, 0x3b404880, 0x61afefff, 0x82aff9cc,
                0x61afef80, 0x61afefff, 0xffffffff, 0xffffffff, 0xe06c75ff, 0xe06c7580, 0x98c379ff,
                0xe5c07bff, 0xe06c75ff, 0x00000080, 0x21252bcc, 0x3b404880,
            ]
        );
    }

    /// gpui-kit은 모르는 키나 잘못된 색을 조용히 기본값으로 대체하므로 여기서 확인한다.
    #[test]
    fn theme_file_has_only_known_keys_and_valid_colors() {
        let file: serde_json::Value = serde_json::from_str(THEME_SET).unwrap();
        for (raw, config) in file["themes"]
            .as_array()
            .unwrap()
            .iter()
            .zip(theme_configs())
        {
            let known = serde_json::to_value(&config.colors).unwrap();
            for (key, value) in raw["colors"].as_object().unwrap() {
                assert_eq!(known.get(key), Some(value), "unknown key: {key}");
                assert!(try_parse_color(value.as_str().unwrap()).is_ok(), "{key}");
            }
        }
    }
}
