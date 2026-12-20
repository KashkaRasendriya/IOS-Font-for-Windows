use crate::catalog::{
    FontRole, EMOJI_BOOK, EMOJI_CHECK, EMOJI_LAPTOP, EMOJI_MOON, EMOJI_PHONE, EMOJI_RESTART,
    EMOJI_SMILE, EMOJI_SUN, EMOJI_WARN, FAMILY_SUMMARIES,
};
use crate::installer::{
    detect_system_font_state, install_ios_pack, restore_windows_defaults, OperationReport,
    ProgressUpdate, SystemFontState,
};
use crate::platform::{
    detect_windows_info, is_elevated, relaunch_elevated, restart_windows_now, set_titlebar_dark,
    to_wide_null, WindowsInfo,
};
use crate::theme::{ease_kashka, lerp_color, Palette, Rgba};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    Install,
    Restore,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn cx(self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn cy(self) -> f32 {
        self.y + self.h * 0.5
    }
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
    pub fn translate(self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.w, self.h)
    }
    pub fn shrink(self, d: f32) -> Self {
        Self::new(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }
}

/// Pure responsive layout computation for any window size (from 260px up to 4K).
#[derive(Debug, Clone)]
pub struct LayoutMetrics {
    pub header: RectF,
    pub theme_btn: RectF,
    pub status_pill: RectF,
    pub stack_card: RectF,
    pub tile_rects: [RectF; 4],
    pub action_card: RectF,
    pub install_btn: RectF,
    pub restore_btn: RectF,
    pub progress_area: Option<RectF>,
    pub footer: RectF,
    pub total_content_h: f32,
    pub modal_card: RectF,
    pub modal_restart_now: RectF,
    pub modal_restart_later: RectF,
}

pub fn compute_layout(vp_w: f32, vp_h: f32, busy: bool) -> LayoutMetrics {
    let pad = if vp_w < 380.0 {
        12.0
    } else if vp_w < 580.0 {
        18.0
    } else {
        24.0
    };
    let max_content_w = 620.0_f32;
    let content_w = (vp_w - pad * 2.0).clamp(220.0, max_content_w);
    let left = ((vp_w - content_w) * 0.5).max(pad);
    let gap = if vp_w < 380.0 { 10.0 } else { 14.0 };

    // Header
    let mut y = pad;
    let header_h = 36.0;
    let header = RectF::new(left, y, content_w, header_h);
    let theme_btn = RectF::new(header.right() - 34.0, y + 1.0, 34.0, 34.0);
    let pill_w = if vp_w < 350.0 { 82.0 } else { 94.0 };
    let status_pill = RectF::new(theme_btn.x - pill_w - 8.0, y + 5.0, pill_w, 26.0);
    y += header_h + gap;

    // Font stack card (2x2 grid on wide, 1-column on compact)
    let two_col = content_w >= 460.0;
    let tile_gap = 8.0;
    let card_pad = 12.0;
    let tile_h = if two_col { 58.0 } else { 48.0 };
    let stack_inner_w = content_w - card_pad * 2.0;
    let stack_h = if two_col {
        card_pad * 2.0 + tile_h * 2.0 + tile_gap
    } else {
        card_pad * 2.0 + tile_h * 4.0 + tile_gap * 3.0
    };
    let stack_card = RectF::new(left, y, content_w, stack_h);

    let mut tile_rects = [RectF::default(); 4];
    if two_col {
        let col_w = (stack_inner_w - tile_gap) * 0.5;
        for (i, slot) in tile_rects.iter_mut().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            *slot = RectF::new(
                left + card_pad + col * (col_w + tile_gap),
                y + card_pad + row * (tile_h + tile_gap),
                col_w,
                tile_h,
            );
        }
    } else {
        for (i, slot) in tile_rects.iter_mut().enumerate() {
            *slot = RectF::new(
                left + card_pad,
                y + card_pad + i as f32 * (tile_h + tile_gap),
                stack_inner_w,
                tile_h,
            );
        }
    }
    y += stack_h + gap;

    // Action card (buttons side-by-side on >= 400px, stacked on narrow)
    let side_by_side = content_w >= 400.0;
    let btn_h = 38.0;
    let btn_gap = 8.0;
    let progress_h = if busy { 48.0 } else { 0.0 };
    let buttons_block_h = if side_by_side {
        btn_h
    } else {
        btn_h * 2.0 + btn_gap
    };
    let action_h = card_pad * 2.0 + buttons_block_h + if busy { 10.0 + progress_h } else { 0.0 };
    let action_card = RectF::new(left, y, content_w, action_h);

    let (install_btn, restore_btn) = if side_by_side {
        let w = (stack_inner_w - btn_gap) * 0.5;
        (
            RectF::new(left + card_pad, y + card_pad, w, btn_h),
            RectF::new(left + card_pad + w + btn_gap, y + card_pad, w, btn_h),
        )
    } else {
        (
            RectF::new(left + card_pad, y + card_pad, stack_inner_w, btn_h),
            RectF::new(
                left + card_pad,
                y + card_pad + btn_h + btn_gap,
                stack_inner_w,
                btn_h,
            ),
        )
    };

    let progress_area = if busy {
        Some(RectF::new(
            left + card_pad,
            y + card_pad + buttons_block_h + 10.0,
            stack_inner_w,
            progress_h,
        ))
    } else {
        None
    };

    y += action_h + 10.0;
    let footer = RectF::new(left, y, content_w, 18.0);
    let total_content_h = footer.bottom() + pad;

    // Restart Modal (always centered in viewport, adapts to tiny widths)
    let modal_w = (vp_w - 28.0).clamp(230.0, 350.0);
    let modal_stack_btns = modal_w < 280.0;
    let modal_h = if modal_stack_btns { 216.0 } else { 176.0 };
    let modal_card = RectF::new(
        (vp_w - modal_w) * 0.5,
        ((vp_h - modal_h) * 0.5).max(12.0),
        modal_w,
        modal_h,
    );
    let m_pad = 16.0;
    let m_inner_w = modal_w - m_pad * 2.0;
    let (modal_restart_now, modal_restart_later) = if modal_stack_btns {
        (
            RectF::new(modal_card.x + m_pad, modal_card.bottom() - m_pad - 78.0, m_inner_w, 35.0),
            RectF::new(modal_card.x + m_pad, modal_card.bottom() - m_pad - 35.0, m_inner_w, 35.0),
        )
    } else {
        let bw = (m_inner_w - 8.0) * 0.5;
        let by = modal_card.bottom() - m_pad - 36.0;
        (
            RectF::new(modal_card.x + m_pad, by, bw, 36.0),
            RectF::new(modal_card.x + m_pad + bw + 8.0, by, bw, 36.0),
        )
    };

    LayoutMetrics {
        header,
        theme_btn,
        status_pill,
        stack_card,
        tile_rects,
        action_card,
        install_btn,
        restore_btn,
        progress_area,
        footer,
        total_content_h,
        modal_card,
        modal_restart_now,
        modal_restart_later,
    }
}

#[cfg(windows)]
mod win32_app {
    use super::*;
    use std::cell::RefCell;
    use windows::core::{w, PCWSTR};
    use windows_numerics::Vector2;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
        D2D_RECT_F, D2D_SIZE_U,
    };
    use windows::Win32::Graphics::Direct2D::{
        D2D1CreateFactory, ID2D1Bitmap, ID2D1Factory, ID2D1HwndRenderTarget,
        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
        D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
        DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetMessageW, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW,
        SetCursor, SetTimer, ShowWindow, TranslateMessage, CW_USEDEFAULT, IDC_ARROW, IDC_HAND,
        MINMAXINFO, MSG, SW_SHOW, WM_APP, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND,
        WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT,
        WM_SIZE, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW,
    };

    const WM_WORKER_WAKE: u32 = WM_APP + 1;
    const ANIM_TIMER_ID: usize = 1;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum PostBorrowAction {
        None,
        RelaunchElevated(&'static str),
        RestartNow,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum HitId {
        None,
        Theme,
        Install,
        Restore,
        ModalRestartNow,
        ModalRestartLater,
    }

    #[derive(Debug, Clone)]
    enum WorkerEvent {
        Progress(ProgressUpdate),
        Done(Result<OperationReport, String>),
    }

    #[derive(Debug, Clone)]
    struct Toast {
        message: String,
        is_error: bool,
        created_at: Instant,
    }

    struct EmojiSet {
        phone: Option<ID2D1Bitmap>,
        laptop: Option<ID2D1Bitmap>,
        book: Option<ID2D1Bitmap>,
        smile: Option<ID2D1Bitmap>,
        sun: Option<ID2D1Bitmap>,
        moon: Option<ID2D1Bitmap>,
        restart: Option<ID2D1Bitmap>,
        check: Option<ID2D1Bitmap>,
        warn: Option<ID2D1Bitmap>,
    }

    struct Fonts {
        title: IDWriteTextFormat,
        heading: IDWriteTextFormat,
        body: IDWriteTextFormat,
        small: IDWriteTextFormat,
        small_right: IDWriteTextFormat,
        btn: IDWriteTextFormat,
        badge: IDWriteTextFormat,
        center_title: IDWriteTextFormat,
        center_body: IDWriteTextFormat,
    }

    struct AppState {
        hwnd: HWND,
        dpi: f32,
        vp_w: f32,
        vp_h: f32,
        scroll_y: f32,
        dark_mode: bool,
        dark_t: f32,
        opened_at: Instant,
        last_tick: Instant,
        timer_active: bool,
        win_info: WindowsInfo,
        elevated: bool,
        elevating: bool,
        system_state: SystemFontState,
        worker_events: Option<Arc<Mutex<Vec<WorkerEvent>>>>,
        active_action: Option<PendingAction>,
        target_progress: f32,
        display_progress: f32,
        progress_label: String,
        progress_detail: String,
        toast: Option<Toast>,
        show_restart_modal: bool,
        modal_t: f32,
        auto_action: Option<PendingAction>,
        mouse_x: f32,
        mouse_y: f32,
        hovered: HitId,
        pressed: HitId,
        hover_theme: f32,
        hover_install: f32,
        hover_restore: f32,
        hover_m_now: f32,
        hover_m_later: f32,
        d2d: ID2D1Factory,
        wic: IWICImagingFactory,
        rt: Option<ID2D1HwndRenderTarget>,
        emojis: Option<EmojiSet>,
        fonts: Fonts,
    }

    thread_local! {
        static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    }

    fn d2d_color(c: Rgba) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        }
    }

    fn d2d_rect(r: RectF) -> D2D_RECT_F {
        D2D_RECT_F {
            left: r.x,
            top: r.y,
            right: r.right(),
            bottom: r.bottom(),
        }
    }

    fn make_text_format(
        dwrite: &IDWriteFactory,
        size: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
    ) -> Result<IDWriteTextFormat, String> {
        unsafe {
            let fmt = dwrite
                .CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!("en-US"),
                )
                .map_err(|e| format!("CreateTextFormat: {e}"))?;
            let _ = fmt.SetTextAlignment(align);
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            Ok(fmt)
        }
    }

    fn decode_png_bitmap(
        wic: &IWICImagingFactory,
        rt: &ID2D1HwndRenderTarget,
        bytes: &[u8],
    ) -> Option<ID2D1Bitmap> {
        unsafe {
            let stream = wic.CreateStream().ok()?;
            stream.InitializeFromMemory(bytes).ok()?;
            let decoder = wic
                .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let converter = wic.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .ok()?;
            rt.CreateBitmapFromWicBitmap(&converter, None).ok()
        }
    }

    impl AppState {
        fn new(hwnd: HWND, auto_action: Option<PendingAction>) -> Result<Self, String> {
            unsafe {
                let d2d: ID2D1Factory =
                    D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                        .map_err(|e| format!("D2D1: {e}"))?;
                let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                    .map_err(|e| format!("DWrite: {e}"))?;
                let wic: IWICImagingFactory =
                    CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                        .map_err(|e| format!("WIC: {e}"))?;

                let fonts = Fonts {
                    title: make_text_format(&dwrite, 19.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                    heading: make_text_format(&dwrite, 13.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                    body: make_text_format(&dwrite, 12.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                    small: make_text_format(&dwrite, 11.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                    small_right: make_text_format(&dwrite, 11.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING)?,
                    btn: make_text_format(&dwrite, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
                    badge: make_text_format(&dwrite, 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
                    center_title: make_text_format(&dwrite, 16.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
                    center_body: make_text_format(&dwrite, 12.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER)?,
                };

                let dpi = (GetDpiForWindow(hwnd) as f32).max(96.0);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let vp_w = ((rc.right - rc.left) as f32 * 96.0 / dpi).max(260.0);
                let vp_h = ((rc.bottom - rc.top) as f32 * 96.0 / dpi).max(240.0);

                let mut s = Self {
                    hwnd,
                    dpi,
                    vp_w,
                    vp_h,
                    scroll_y: 0.0,
                    dark_mode: true,
                    dark_t: 1.0,
                    opened_at: Instant::now(),
                    last_tick: Instant::now(),
                    timer_active: false,
                    win_info: detect_windows_info(),
                    elevated: is_elevated(),
                    elevating: false,
                    system_state: detect_system_font_state(),
                    worker_events: None,
                    active_action: None,
                    target_progress: 0.0,
                    display_progress: 0.0,
                    progress_label: String::new(),
                    progress_detail: String::new(),
                    toast: None,
                    show_restart_modal: false,
                    modal_t: 0.0,
                    auto_action,
                    mouse_x: -1.0,
                    mouse_y: -1.0,
                    hovered: HitId::None,
                    pressed: HitId::None,
                    hover_theme: 0.0,
                    hover_install: 0.0,
                    hover_restore: 0.0,
                    hover_m_now: 0.0,
                    hover_m_later: 0.0,
                    d2d,
                    wic,
                    rt: None,
                    emojis: None,
                    fonts,
                };
                set_titlebar_dark(hwnd, true);
                s.ensure_anim_timer();
                Ok(s)
            }
        }

        fn ensure_rt(&mut self) {
            if self.rt.is_some() {
                return;
            }
            unsafe {
                let mut rc = RECT::default();
                let _ = GetClientRect(self.hwnd, &mut rc);
                let px_w = (rc.right - rc.left).max(1) as u32;
                let px_h = (rc.bottom - rc.top).max(1) as u32;

                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: self.dpi,
                    dpiY: self.dpi,
                    ..Default::default()
                };
                let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                    hwnd: self.hwnd,
                    pixelSize: D2D_SIZE_U {
                        width: px_w,
                        height: px_h,
                    },
                    ..Default::default()
                };
                if let Ok(rt) = self.d2d.CreateHwndRenderTarget(&props, &hwnd_props) {
                    rt.SetDpi(self.dpi, self.dpi);
                    self.emojis = Some(EmojiSet {
                        phone: decode_png_bitmap(&self.wic, &rt, EMOJI_PHONE),
                        laptop: decode_png_bitmap(&self.wic, &rt, EMOJI_LAPTOP),
                        book: decode_png_bitmap(&self.wic, &rt, EMOJI_BOOK),
                        smile: decode_png_bitmap(&self.wic, &rt, EMOJI_SMILE),
                        sun: decode_png_bitmap(&self.wic, &rt, EMOJI_SUN),
                        moon: decode_png_bitmap(&self.wic, &rt, EMOJI_MOON),
                        restart: decode_png_bitmap(&self.wic, &rt, EMOJI_RESTART),
                        check: decode_png_bitmap(&self.wic, &rt, EMOJI_CHECK),
                        warn: decode_png_bitmap(&self.wic, &rt, EMOJI_WARN),
                    });
                    self.rt = Some(rt);
                }
            }
        }

        fn ensure_anim_timer(&mut self) {
            if !self.timer_active {
                unsafe {
                    SetTimer(Some(self.hwnd), ANIM_TIMER_ID, 16, None);
                }
                self.timer_active = true;
                self.last_tick = Instant::now();
            }
        }

        fn stop_anim_timer(&mut self) {
            if self.timer_active {
                unsafe {
                    let _ = KillTimer(Some(self.hwnd), ANIM_TIMER_ID);
                }
                self.timer_active = false;
            }
        }

        fn invalidate(&self) {
            unsafe {
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        }

        fn start_action(&mut self, action: PendingAction) -> PostBorrowAction {
            if self.active_action.is_some() || self.elevating {
                return PostBorrowAction::None;
            }
            if !self.elevated {
                self.elevating = true;
                let flag = match action {
                    PendingAction::Install => "--action=install",
                    PendingAction::Restore => "--action=restore",
                };
                return PostBorrowAction::RelaunchElevated(flag);
            }

            let queue = Arc::new(Mutex::new(Vec::new()));
            self.worker_events = Some(Arc::clone(&queue));
            self.active_action = Some(action);
            self.target_progress = 0.05;
            self.display_progress = 0.02;
            self.progress_label = match action {
                PendingAction::Install => "Installing iOS Pack".to_string(),
                PendingAction::Restore => "Restoring Defaults".to_string(),
            };
            self.progress_detail = "Preparing...".to_string();
            self.ensure_anim_timer();
            self.invalidate();

            let hwnd_raw = self.hwnd.0 as usize;
            thread::spawn(move || {
                let wake = move || unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                        WM_WORKER_WAKE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                };
                let q_prog = Arc::clone(&queue);
                let res = match action {
                    PendingAction::Install => install_ios_pack(move |u| {
                        if let Ok(mut g) = q_prog.lock() {
                            g.push(WorkerEvent::Progress(u));
                        }
                        wake();
                    }),
                    PendingAction::Restore => restore_windows_defaults(move |u| {
                        if let Ok(mut g) = q_prog.lock() {
                            g.push(WorkerEvent::Progress(u));
                        }
                        wake();
                    }),
                };
                if let Ok(mut g) = queue.lock() {
                    g.push(WorkerEvent::Done(res));
                }
                wake();
            });
            PostBorrowAction::None
        }

        fn poll_worker(&mut self) {
            let mut finished = None;
            if let Some(q) = &self.worker_events
                && let Ok(mut events) = q.lock()
            {
                for evt in events.drain(..) {
                    match evt {
                        WorkerEvent::Progress(u) => {
                            self.target_progress = u.fraction.clamp(0.0, 1.0);
                            self.progress_label = u.label;
                            self.progress_detail = u.detail;
                        }
                        WorkerEvent::Done(r) => finished = Some(r),
                    }
                }
            }
            if let Some(res) = finished {
                self.worker_events = None;
                self.active_action = None;
                self.system_state = detect_system_font_state();
                match res {
                    Ok(report) => {
                        self.target_progress = 1.0;
                        if report.needs_restart {
                            self.show_restart_modal = true;
                        }
                        self.toast = Some(Toast {
                            message: report.summary,
                            is_error: false,
                            created_at: Instant::now(),
                        });
                    }
                    Err(err) => {
                        self.toast = Some(Toast {
                            message: err,
                            is_error: true,
                            created_at: Instant::now(),
                        });
                    }
                }
                self.ensure_anim_timer();
                self.invalidate();
            }
        }

        fn layout(&self) -> LayoutMetrics {
            compute_layout(self.vp_w, self.vp_h, self.active_action.is_some())
        }

        fn hit_test(&self, x: f32, y: f32) -> HitId {
            let l = self.layout();
            if self.show_restart_modal {
                if l.modal_restart_now.contains(x, y) {
                    return HitId::ModalRestartNow;
                }
                if l.modal_restart_later.contains(x, y) {
                    return HitId::ModalRestartLater;
                }
                return HitId::None;
            }
            let sy = y + self.scroll_y;
            if l.theme_btn.contains(x, sy) {
                return HitId::Theme;
            }
            if self.active_action.is_none() {
                if l.install_btn.contains(x, sy) {
                    return HitId::Install;
                }
                if l.restore_btn.contains(x, sy) {
                    return HitId::Restore;
                }
            }
            HitId::None
        }

        fn handle_click(&mut self, hit: HitId) -> PostBorrowAction {
            let post = match hit {
                HitId::Theme => {
                    self.dark_mode = !self.dark_mode;
                    set_titlebar_dark(self.hwnd, self.dark_mode);
                    self.ensure_anim_timer();
                    PostBorrowAction::None
                }
                HitId::Install => self.start_action(PendingAction::Install),
                HitId::Restore => self.start_action(PendingAction::Restore),
                HitId::ModalRestartNow => PostBorrowAction::RestartNow,
                HitId::ModalRestartLater => {
                    self.show_restart_modal = false;
                    self.ensure_anim_timer();
                    PostBorrowAction::None
                }
                HitId::None => PostBorrowAction::None,
            };
            self.invalidate();
            post
        }

        fn show_error_toast(&mut self, message: String) {
            self.toast = Some(Toast {
                message,
                is_error: true,
                created_at: Instant::now(),
            });
            self.ensure_anim_timer();
            self.invalidate();
        }

        fn tick_animations(&mut self) {
            if let Some(action) = self.auto_action.take()
                && self.elevated
            {
                let _ = self.start_action(action);
            }

            let now = Instant::now();
            let dt = (now - self.last_tick).as_secs_f32().clamp(0.001, 0.05);
            self.last_tick = now;

            let mut animating = false;

            let step_toward = |cur: &mut f32, target: f32, dur: f32, flag: &mut bool| {
                if (*cur - target).abs() > 0.004 {
                    let delta = dt / dur;
                    if *cur < target {
                        *cur = (*cur + delta).min(target);
                    } else {
                        *cur = (*cur - delta).max(target);
                    }
                    *flag = true;
                } else {
                    *cur = target;
                }
            };

            step_toward(&mut self.dark_t, if self.dark_mode { 1.0 } else { 0.0 }, 0.20, &mut animating);
            step_toward(&mut self.modal_t, if self.show_restart_modal { 1.0 } else { 0.0 }, 0.22, &mut animating);
            step_toward(&mut self.hover_theme, if self.hovered == HitId::Theme { 1.0 } else { 0.0 }, 0.14, &mut animating);
            step_toward(&mut self.hover_install, if self.hovered == HitId::Install { 1.0 } else { 0.0 }, 0.14, &mut animating);
            step_toward(&mut self.hover_restore, if self.hovered == HitId::Restore { 1.0 } else { 0.0 }, 0.14, &mut animating);
            step_toward(&mut self.hover_m_now, if self.hovered == HitId::ModalRestartNow { 1.0 } else { 0.0 }, 0.14, &mut animating);
            step_toward(&mut self.hover_m_later, if self.hovered == HitId::ModalRestartLater { 1.0 } else { 0.0 }, 0.14, &mut animating);

            if (self.display_progress - self.target_progress).abs() > 0.002 {
                let alpha = 1.0 - (-dt * 8.5).exp();
                self.display_progress += (self.target_progress - self.display_progress) * alpha;
                animating = true;
            } else {
                self.display_progress = self.target_progress;
            }

            if self.opened_at.elapsed().as_secs_f32() < 0.55 {
                animating = true;
            }

            if let Some(toast) = &self.toast {
                let age = toast.created_at.elapsed().as_secs_f32();
                if age > 4.2 {
                    self.toast = None;
                    animating = true;
                } else {
                    animating = true;
                }
            }

            if animating || self.active_action.is_some() {
                self.invalidate();
            } else {
                self.stop_anim_timer();
            }
        }

        fn paint(&mut self) {
            self.ensure_rt();
            let Some(rt) = self.rt.clone() else {
                return;
            };
            let p = Palette::blended(ease_kashka(self.dark_t));
            let l = self.layout();
            let max_scroll = (l.total_content_h - self.vp_h).max(0.0);
            self.scroll_y = self.scroll_y.clamp(0.0, max_scroll);
            let sy = -self.scroll_y;
            let elapsed = self.opened_at.elapsed().as_secs_f32();
            let rev = |delay: f32| -> f32 { (1.0 - ease_kashka(((elapsed - delay) / 0.26).clamp(0.0, 1.0))) * 6.0 };

            unsafe {
                rt.BeginDraw();
                rt.Clear(Some(&d2d_color(p.canvas)));

                // 1. Header
                let hy = sy + rev(0.0);
                let header = l.header.translate(0.0, hy);
                draw_text(&rt, "iOS Fonts", &self.fonts.title, header, p.headings);

                // Status pill
                let pill = l.status_pill.translate(0.0, hy);
                let (pill_label, pill_accent) = match self.system_state {
                    SystemFontState::IosPackActive => ("iOS Active", p.jewel_emerald),
                    SystemFontState::WindowsDefault => ("Default", p.jewel_blue),
                    SystemFontState::PartialOrCustom => ("Custom", p.jewel_amber),
                };
                draw_tactile_box(&rt, pill, 7.0, p.badge_top, p.badge_bottom, p.badge_border, p.card_rim, p.shadow);
                draw_glow_dot(&rt, pill.x + 11.0, pill.cy(), 3.2, pill_accent);
                let pill_text_rc = RectF::new(pill.x + 16.0, pill.y, pill.w - 20.0, pill.h);
                draw_text(&rt, pill_label, &self.fonts.badge, pill_text_rc, p.headings);

                // Theme button with Sun/Moon iOS Emoji
                let t_press = if self.pressed == HitId::Theme { 0.8 } else { 0.0 };
                let tbtn = l.theme_btn.translate(0.0, hy + t_press);
                draw_tactile_box(
                    &rt,
                    tbtn,
                    8.0,
                    lerp_color(p.btn_top, p.btn_hover_top, self.hover_theme),
                    lerp_color(p.btn_bottom, p.btn_hover_bottom, self.hover_theme),
                    p.btn_border,
                    p.btn_rim,
                    p.shadow,
                );
                let theme_glow = if self.dark_mode { p.jewel_amber } else { p.jewel_indigo };
                draw_jewel_glow(&rt, tbtn.cx(), tbtn.cy(), 13.0, theme_glow);
                if let Some(em) = &self.emojis {
                    let bmp = if self.dark_mode { &em.sun } else { &em.moon };
                    draw_emoji(&rt, bmp.as_ref(), tbtn.cx(), tbtn.cy(), 18.0);
                }

                // 2. Font Stack Card
                let fy = sy + rev(0.06);
                let stack_card = l.stack_card.translate(0.0, fy);
                draw_tactile_box(&rt, stack_card, 12.0, p.card_top, p.card_bottom, p.card_border, p.card_rim, p.shadow);

                for (idx, fam) in FAMILY_SUMMARIES.iter().enumerate() {
                    let tr = l.tile_rects[idx].translate(0.0, fy);
                    draw_tactile_well(&rt, tr, 9.0, p);
                    let accent = match fam.role {
                        FontRole::UiSans => p.jewel_blue,
                        FontRole::CodingMono => p.jewel_violet,
                        FontRole::EditorialSerif => p.jewel_emerald,
                        FontRole::SystemEmoji => p.jewel_amber,
                    };
                    let ex = tr.x + 22.0;
                    let ey = tr.cy();
                    draw_jewel_glow(&rt, ex, ey, 14.0, accent);
                    if let Some(em) = &self.emojis {
                        let bmp = match fam.role {
                            FontRole::UiSans => &em.phone,
                            FontRole::CodingMono => &em.laptop,
                            FontRole::EditorialSerif => &em.book,
                            FontRole::SystemEmoji => &em.smile,
                        };
                        draw_emoji(&rt, bmp.as_ref(), ex, ey, 21.0);
                    }
                    let text_x = tr.x + 42.0;
                    let text_w = (tr.w - 50.0).max(40.0);
                    draw_text(&rt, fam.name, &self.fonts.heading, RectF::new(text_x, tr.y + 6.0, text_w, 18.0), p.headings);
                    draw_text(&rt, fam.replaces, &self.fonts.small, RectF::new(text_x, tr.y + 24.0, text_w, 16.0), p.muted);
                }

                // 3. Action Card
                let ay = sy + rev(0.12);
                let action_card = l.action_card.translate(0.0, ay);
                draw_tactile_box(&rt, action_card, 12.0, p.card_top, p.card_bottom, p.card_border, p.card_rim, p.shadow);

                let busy = self.active_action.is_some();
                let i_press = if self.pressed == HitId::Install { 0.8 } else { 0.0 };
                let r_press = if self.pressed == HitId::Restore { 0.8 } else { 0.0 };
                let ibtn = l.install_btn.translate(0.0, ay + i_press);
                let rbtn = l.restore_btn.translate(0.0, ay + r_press);

                if busy {
                    draw_tactile_well(&rt, ibtn, 8.0, p);
                    draw_text(&rt, "Install iOS Pack", &self.fonts.btn, ibtn, p.muted);
                    draw_tactile_well(&rt, rbtn, 8.0, p);
                    draw_text(&rt, "Restore Default", &self.fonts.btn, rbtn, p.muted);
                } else {
                    draw_tactile_box(
                        &rt,
                        ibtn,
                        8.0,
                        lerp_color(p.primary_top, p.primary_hover_top, self.hover_install),
                        lerp_color(p.primary_bottom, p.primary_hover_bottom, self.hover_install),
                        p.card_border,
                        p.primary_rim,
                        p.shadow,
                    );
                    draw_text(&rt, "Install iOS Pack", &self.fonts.btn, ibtn, p.primary_text);

                    draw_tactile_box(
                        &rt,
                        rbtn,
                        8.0,
                        lerp_color(p.btn_top, p.danger_top, self.hover_restore),
                        lerp_color(p.btn_bottom, p.danger_bottom, self.hover_restore),
                        lerp_color(p.btn_border, p.danger_border, self.hover_restore),
                        p.btn_rim,
                        p.shadow,
                    );
                    draw_text(
                        &rt,
                        "Restore Default",
                        &self.fonts.btn,
                        rbtn,
                        lerp_color(p.headings, p.danger_text, self.hover_restore),
                    );
                }

                // Progress bar (only while working)
                if let Some(pa) = l.progress_area {
                    let pa = pa.translate(0.0, ay);
                    draw_text(&rt, &self.progress_label, &self.fonts.small, RectF::new(pa.x, pa.y, pa.w * 0.78, 16.0), p.headings);
                    let pct = format!("{}%", (self.display_progress * 100.0).round() as u32);
                    draw_text(&rt, &pct, &self.fonts.small_right, RectF::new(pa.x + pa.w * 0.78, pa.y, pa.w * 0.22, 16.0), p.muted);

                    let bar = RectF::new(pa.x, pa.y + 20.0, pa.w, 8.0);
                    draw_tactile_well(&rt, bar, 4.0, p);
                    let fill_w = (bar.w * self.display_progress.clamp(0.03, 1.0)).max(8.0);
                    let fill = RectF::new(bar.x + 1.0, bar.y + 1.0, (fill_w - 2.0).max(4.0), bar.h - 2.0);
                    draw_tactile_box(&rt, fill, 3.0, p.progress_top, p.progress_bottom, Rgba::rgba(0, 0, 0, 0), p.primary_rim, Rgba::rgba(0, 0, 0, 0));

                    draw_text(&rt, &self.progress_detail, &self.fonts.small, RectF::new(pa.x, pa.y + 32.0, pa.w, 16.0), p.muted);
                }

                // 4. Footer
                let footer = l.footer.translate(0.0, sy + rev(0.16));
                let meta = format!(
                    "{} · {}",
                    self.win_info.product_label,
                    if self.elevated { "Admin" } else { "UAC" }
                );
                draw_text(&rt, &meta, &self.fonts.small, footer, p.muted);

                // 5. Floating Toast
                if let Some(toast) = &self.toast {
                    let age = toast.created_at.elapsed().as_secs_f32();
                    let enter = ease_kashka((age / 0.22).clamp(0.0, 1.0));
                    let exit = if age > 3.8 {
                        1.0 - ease_kashka(((age - 3.8) / 0.35).clamp(0.0, 1.0))
                    } else {
                        1.0
                    };
                    let vis = (enter * exit).clamp(0.0, 1.0);
                    if vis > 0.02 {
                        let tw = (self.vp_w - 32.0).clamp(200.0, 320.0);
                        let tr = RectF::new((self.vp_w - tw) * 0.5, 10.0 - (1.0 - enter) * 14.0, tw, 36.0);
                        let border = if toast.is_error { p.danger_border } else { p.card_border };
                        draw_tactile_box(&rt, tr, 10.0, p.card_top, p.card_bottom, border, p.card_rim, p.shadow);
                        if let Some(em) = &self.emojis {
                            let bmp = if toast.is_error { &em.warn } else { &em.check };
                            draw_emoji(&rt, bmp.as_ref(), tr.x + 18.0, tr.cy(), 17.0);
                        }
                        let txt_col = if toast.is_error { p.danger_text } else { p.headings };
                        draw_text(&rt, &toast.message, &self.fonts.body, RectF::new(tr.x + 34.0, tr.y, tr.w - 44.0, tr.h), txt_col);
                    }
                }

                // 6. Animated Restart Modal Dialog (Restart Now / Restart Later)
                if self.modal_t > 0.01 {
                    let mt = ease_kashka(self.modal_t);
                    let scrim = p.scrim.with_alpha(p.scrim.a * mt);
                    if let Ok(brush) = rt.CreateSolidColorBrush(&d2d_color(scrim), None) {
                        rt.FillRectangle(&d2d_rect(RectF::new(0.0, 0.0, self.vp_w, self.vp_h)), &brush);
                    }

                    let offset_y = (1.0 - mt) * 14.0;
                    let mc = l.modal_card.translate(0.0, offset_y);
                    draw_tactile_box(&rt, mc, 14.0, p.card_top, p.card_bottom, p.card_border, p.card_rim, p.shadow);

                    draw_jewel_glow(&rt, mc.cx(), mc.y + 34.0, 18.0, p.jewel_blue);
                    if let Some(em) = &self.emojis {
                        draw_emoji(&rt, em.restart.as_ref(), mc.cx(), mc.y + 34.0, 28.0);
                    }
                    draw_text(&rt, "Restart Required", &self.fonts.center_title, RectF::new(mc.x + 16.0, mc.y + 58.0, mc.w - 32.0, 24.0), p.headings);
                    draw_text(&rt, "Restart Windows to apply changes.", &self.fonts.center_body, RectF::new(mc.x + 16.0, mc.y + 84.0, mc.w - 32.0, 22.0), p.muted);

                    let n_press = if self.pressed == HitId::ModalRestartNow { 0.8 } else { 0.0 };
                    let l_press = if self.pressed == HitId::ModalRestartLater { 0.8 } else { 0.0 };
                    let m_now = l.modal_restart_now.translate(0.0, offset_y + n_press);
                    let m_later = l.modal_restart_later.translate(0.0, offset_y + l_press);

                    draw_tactile_box(
                        &rt,
                        m_now,
                        8.0,
                        lerp_color(p.primary_top, p.primary_hover_top, self.hover_m_now),
                        lerp_color(p.primary_bottom, p.primary_hover_bottom, self.hover_m_now),
                        p.card_border,
                        p.primary_rim,
                        p.shadow,
                    );
                    draw_text(&rt, "Restart Now", &self.fonts.btn, m_now, p.primary_text);

                    draw_tactile_box(
                        &rt,
                        m_later,
                        8.0,
                        lerp_color(p.btn_top, p.btn_hover_top, self.hover_m_later),
                        lerp_color(p.btn_bottom, p.btn_hover_bottom, self.hover_m_later),
                        p.btn_border,
                        p.btn_rim,
                        p.shadow,
                    );
                    draw_text(&rt, "Restart Later", &self.fonts.btn, m_later, p.headings);
                }

                if rt.EndDraw(None, None).is_err() {
                    self.rt = None;
                    self.emojis = None;
                }
            }
        }
    }

    fn pt(x: f32, y: f32) -> Vector2 {
        Vector2 { X: x, Y: y }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tactile_box(
        rt: &ID2D1HwndRenderTarget,
        rect: RectF,
        radius: f32,
        top: Rgba,
        bottom: Rgba,
        border: Rgba,
        rim: Rgba,
        shadow: Rgba,
    ) {
        unsafe {
            if shadow.a > 0.005 {
                let sr = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(rect.translate(0.0, 2.0)),
                    radiusX: radius,
                    radiusY: radius,
                };
                if let Ok(sb) = rt.CreateSolidColorBrush(&d2d_color(shadow), None) {
                    rt.FillRoundedRectangle(&sr, &sb);
                }
            }

            let rr = D2D1_ROUNDED_RECT {
                rect: d2d_rect(rect),
                radiusX: radius,
                radiusY: radius,
            };
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(top) },
                D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(bottom) },
            ];
            if let Ok(sc) = rt.CreateGradientStopCollection(
                &stops,
                windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2,
                windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP,
            ) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: pt(rect.x, rect.y),
                    endPoint: pt(rect.x, rect.bottom()),
                };
                if let Ok(grad) = rt.CreateLinearGradientBrush(&props, None, &sc) {
                    rt.FillRoundedRectangle(&rr, &grad);
                }
            }

            let pad = (radius * 0.7).max(4.0);
            if rim.a > 0.005
                && rect.w > pad * 2.0
                && let Ok(rb) = rt.CreateSolidColorBrush(&d2d_color(rim), None)
            {
                rt.DrawLine(
                    pt(rect.x + pad, rect.y + 1.0),
                    pt(rect.right() - pad, rect.y + 1.0),
                    &rb,
                    1.0,
                    None,
                );
            }

            if border.a > 0.005
                && let Ok(bb) = rt.CreateSolidColorBrush(&d2d_color(border), None)
            {
                let inset = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(rect.shrink(0.5)),
                    radiusX: (radius - 0.5).max(0.0),
                    radiusY: (radius - 0.5).max(0.0),
                };
                rt.DrawRoundedRectangle(&inset, &bb, 1.0, None);
            }
        }
    }

    fn draw_tactile_well(rt: &ID2D1HwndRenderTarget, rect: RectF, radius: f32, p: Palette) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: d2d_rect(rect),
                radiusX: radius,
                radiusY: radius,
            };
            if let Ok(bg) = rt.CreateSolidColorBrush(&d2d_color(p.well_bg), None) {
                rt.FillRoundedRectangle(&rr, &bg);
            }
            let pad = (radius * 0.6).max(3.0);
            if rect.w > pad * 2.0
                && let Ok(sh) = rt.CreateSolidColorBrush(&d2d_color(p.well_inner_shadow), None)
            {
                rt.DrawLine(
                    pt(rect.x + pad, rect.y + 1.0),
                    pt(rect.right() - pad, rect.y + 1.0),
                    &sh,
                    1.0,
                    None,
                );
            }
            if let Ok(bb) = rt.CreateSolidColorBrush(&d2d_color(p.well_border), None) {
                let inset = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(rect.shrink(0.5)),
                    radiusX: (radius - 0.5).max(0.0),
                    radiusY: (radius - 0.5).max(0.0),
                };
                rt.DrawRoundedRectangle(&inset, &bb, 1.0, None);
            }
        }
    }

    fn draw_jewel_glow(rt: &ID2D1HwndRenderTarget, cx: f32, cy: f32, radius: f32, col: Rgba) {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(col.with_alpha(0.24)) },
                D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(col.with_alpha(0.0)) },
            ];
            if let Ok(sc) = rt.CreateGradientStopCollection(
                &stops,
                windows::Win32::Graphics::Direct2D::D2D1_GAMMA_2_2,
                windows::Win32::Graphics::Direct2D::D2D1_EXTEND_MODE_CLAMP,
            ) {
                let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center: pt(cx, cy),
                    gradientOriginOffset: pt(0.0, 0.0),
                    radiusX: radius,
                    radiusY: radius,
                };
                if let Ok(rb) = rt.CreateRadialGradientBrush(&props, None, &sc) {
                    rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &rb,
                    );
                }
            }
        }
    }

    fn draw_glow_dot(rt: &ID2D1HwndRenderTarget, cx: f32, cy: f32, r: f32, col: Rgba) {
        draw_jewel_glow(rt, cx, cy, r * 2.4, col);
        unsafe {
            if let Ok(b) = rt.CreateSolidColorBrush(&d2d_color(col), None) {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: r,
                        radiusY: r,
                    },
                    &b,
                );
            }
        }
    }

    fn draw_emoji(
        rt: &ID2D1HwndRenderTarget,
        bmp: Option<&ID2D1Bitmap>,
        cx: f32,
        cy: f32,
        size: f32,
    ) {
        if let Some(b) = bmp {
            let half = size * 0.5;
            let dst = D2D_RECT_F {
                left: cx - half,
                top: cy - half,
                right: cx + half,
                bottom: cy + half,
            };
            unsafe {
                rt.DrawBitmap(b, Some(&dst), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
        }
    }

    fn draw_text(
        rt: &ID2D1HwndRenderTarget,
        text: &str,
        fmt: &IDWriteTextFormat,
        rect: RectF,
        color: Rgba,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&d2d_color(color), None) {
                rt.DrawText(
                    &wide,
                    fmt,
                    &d2d_rect(rect),
                    &brush,
                    windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            match msg {
                WM_ERASEBKGND => LRESULT(1),
                WM_GETMINMAXINFO => {
                    let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
                    mmi.ptMinTrackSize.x = 290;
                    mmi.ptMinTrackSize.y = 300;
                    LRESULT(0)
                }
                WM_DPICHANGED => {
                    let new_dpi = (wparam.0 & 0xFFFF) as f32;
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.dpi = new_dpi.max(96.0);
                            if let Some(rt) = &app.rt {
                                rt.SetDpi(app.dpi, app.dpi);
                            }
                            app.invalidate();
                        }
                    });
                    LRESULT(0)
                }
                WM_SIZE => {
                    let px_w = (lparam.0 & 0xFFFF) as u32;
                    let px_h = ((lparam.0 >> 16) & 0xFFFF) as u32;
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.vp_w = (px_w as f32 * 96.0 / app.dpi).max(260.0);
                            app.vp_h = (px_h as f32 * 96.0 / app.dpi).max(240.0);
                            if let Some(rt) = &app.rt {
                                let _ = rt.Resize(&D2D_SIZE_U {
                                    width: px_w.max(1),
                                    height: px_h.max(1),
                                });
                            }
                            app.invalidate();
                        }
                    });
                    LRESULT(0)
                }
                WM_MOUSEWHEEL => {
                    let delta = ((wparam.0 >> 16) as i16) as f32 / 120.0;
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                            && !app.show_restart_modal
                        {
                            app.scroll_y -= delta * 36.0;
                            app.invalidate();
                        }
                    });
                    LRESULT(0)
                }
                WM_MOUSEMOVE => {
                    let x_px = (lparam.0 & 0xFFFF) as i16 as f32;
                    let y_px = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.mouse_x = x_px * 96.0 / app.dpi;
                            app.mouse_y = y_px * 96.0 / app.dpi;
                            let hit = app.hit_test(app.mouse_x, app.mouse_y);
                            if hit != app.hovered {
                                app.hovered = hit;
                                app.ensure_anim_timer();
                            }
                            let cursor_id = if hit == HitId::None { IDC_ARROW } else { IDC_HAND };
                            if let Ok(cur) = LoadCursorW(None, cursor_id) {
                                SetCursor(Some(cur));
                            }
                        }
                    });
                    LRESULT(0)
                }
                WM_LBUTTONDOWN => {
                    let x_px = (lparam.0 & 0xFFFF) as i16 as f32;
                    let y_px = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            let x = x_px * 96.0 / app.dpi;
                            let y = y_px * 96.0 / app.dpi;
                            app.pressed = app.hit_test(x, y);
                            app.invalidate();
                        }
                    });
                    LRESULT(0)
                }
                WM_LBUTTONUP => {
                    let x_px = (lparam.0 & 0xFFFF) as i16 as f32;
                    let y_px = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                    let post = APP
                        .try_with(|cell| {
                            if let Ok(mut guard) = cell.try_borrow_mut()
                                && let Some(app) = guard.as_mut()
                            {
                                let x = x_px * 96.0 / app.dpi;
                                let y = y_px * 96.0 / app.dpi;
                                let hit = app.hit_test(x, y);
                                let was = app.pressed;
                                app.pressed = HitId::None;
                                if hit != HitId::None && hit == was {
                                    return app.handle_click(hit);
                                }
                                app.invalidate();
                            }
                            PostBorrowAction::None
                        })
                        .unwrap_or(PostBorrowAction::None);
                    // Run re-entrant OS calls (UAC ShellExecuteW, DestroyWindow, shutdown) outside RefCell borrow.
                    match post {
                        PostBorrowAction::RelaunchElevated(flag) => {
                            match relaunch_elevated(hwnd, Some(flag)) {
                                Ok(()) => {
                                    let _ = DestroyWindow(hwnd);
                                }
                                Err(err) => {
                                    let _ = APP.try_with(|cell| {
                                        if let Ok(mut guard) = cell.try_borrow_mut()
                                            && let Some(app) = guard.as_mut()
                                        {
                                            app.elevating = false;
                                            app.show_error_toast(err);
                                        }
                                    });
                                }
                            }
                        }
                        PostBorrowAction::RestartNow => {
                            if let Err(err) = restart_windows_now() {
                                let _ = APP.try_with(|cell| {
                                    if let Ok(mut guard) = cell.try_borrow_mut()
                                        && let Some(app) = guard.as_mut()
                                    {
                                        app.show_restart_modal = false;
                                        app.show_error_toast(err);
                                    }
                                });
                            }
                        }
                        PostBorrowAction::None => {}
                    }
                    LRESULT(0)
                }
                WM_TIMER => {
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.tick_animations();
                        }
                    });
                    LRESULT(0)
                }
                WM_WORKER_WAKE => {
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.poll_worker();
                        }
                    });
                    LRESULT(0)
                }
                WM_PAINT => {
                    let mut ps = PAINTSTRUCT::default();
                    let _ = BeginPaint(hwnd, &mut ps);
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut()
                            && let Some(app) = guard.as_mut()
                        {
                            app.paint();
                        }
                    });
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    let _ = APP.try_with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut() {
                            *guard = None;
                        }
                    });
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    pub fn run_window(auto_action: Option<PendingAction>) -> Result<(), String> {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

            let hinst: HINSTANCE = GetModuleHandleW(None)
                .map_err(|e| format!("Module handle error: {e}"))?
                .into();
            let class_name = to_wide_null("KashkaIosFontWindow");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc);

            let title = to_wide_null("iOS Fonts");
            let hwnd = CreateWindowExW(
                Default::default(),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                520,
                400,
                None,
                None,
                Some(hinst),
                None,
            )
            .map_err(|e| format!("Window creation failed: {e}"))?;

            let state = AppState::new(hwnd, auto_action)?;
            let _ = APP.try_with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    *guard = Some(state);
                }
            });

            let _ = ShowWindow(hwnd, SW_SHOW);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            CoUninitialize();
            Ok(())
        }
    }
}

#[cfg(windows)]
pub fn run(auto_action: Option<PendingAction>) -> Result<(), String> {
    win32_app::run_window(auto_action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_adapts_between_compact_and_wide_windows() {
        let compact = compute_layout(340.0, 420.0, false);
        let wide = compute_layout(720.0, 540.0, true);

        // Compact stacks tiles vertically (same x) and stacks buttons vertically
        assert_eq!(compact.tile_rects[0].x, compact.tile_rects[1].x);
        assert!(compact.restore_btn.y > compact.install_btn.y);

        // Wide uses 2x2 grid and side-by-side buttons + progress bar
        assert!(wide.tile_rects[1].x > wide.tile_rects[0].x);
        assert_eq!(wide.install_btn.y, wide.restore_btn.y);
        assert!(wide.progress_area.is_some());

        // Modal stays inside viewport on both sizes
        assert!(compact.modal_card.x >= 0.0 && compact.modal_card.right() <= 340.0);
        assert!(wide.modal_card.x >= 0.0 && wide.modal_card.right() <= 720.0);
    }

    #[test]
    fn refcell_reentrancy_guard_never_panics() {
        let cell = std::cell::RefCell::new(Some(1u32));
        let _outer = cell.borrow_mut();
        // Simulates a re-entrant Win32 message while outer borrow is held: must not panic.
        assert!(cell.try_borrow_mut().is_err());
    }
}
