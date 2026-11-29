mod calc;

use calc::{Calculator, Op};
use gpui::{
    App, Application, Bounds, Context, FocusHandle, Hsla, KeyDownEvent, SharedString, TitlebarOptions,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

#[derive(Clone, Copy)]
enum Key {
    Digit(u8),
    Dot,
    Op(Op),
    Equals,
    Clear,
    Negate,
    Percent,
}

#[derive(Clone, Copy)]
enum Kind {
    Function,
    Number,
    Operator,
}

struct CalculatorView {
    calc: Calculator,
    focus_handle: FocusHandle,
}

impl CalculatorView {
    fn press(&mut self, key: Key, cx: &mut Context<Self>) {
        let c = &mut self.calc;
        match key {
            Key::Digit(d) => c.digit(d),
            Key::Dot => c.dot(),
            Key::Op(op) => c.operator(op),
            Key::Equals => c.equals(),
            Key::Clear => c.clear(),
            Key::Negate => c.negate(),
            Key::Percent => c.percent(),
        }
        cx.notify();
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        if ks.modifiers.platform || ks.modifiers.control {
            return;
        }
        let key = match ks.key.as_str() {
            "enter" => Some(Key::Equals),
            "escape" => Some(Key::Clear),
            "backspace" | "delete" => {
                self.calc.backspace();
                cx.notify();
                return;
            }
            _ => match ks.key_char.as_deref().unwrap_or(&ks.key) {
                d @ ("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") => {
                    Some(Key::Digit(d.as_bytes()[0] - b'0'))
                }
                "." | "," => Some(Key::Dot),
                "+" => Some(Key::Op(Op::Add)),
                "-" => Some(Key::Op(Op::Sub)),
                "*" | "x" => Some(Key::Op(Op::Mul)),
                "/" => Some(Key::Op(Op::Div)),
                "=" => Some(Key::Equals),
                "%" => Some(Key::Percent),
                "c" => Some(Key::Clear),
                "n" | "_" => Some(Key::Negate),
                _ => None,
            },
        };
        if let Some(key) = key {
            self.press(key, cx);
            cx.stop_propagation();
        }
    }

    fn button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        key: Key,
        kind: Kind,
        wide: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = matches!(key, Key::Op(op) if self.calc.pending_op() == Some(op));
        let (bg, fg): (Hsla, Hsla) = match (kind, selected) {
            (Kind::Operator, true) => (rgb(0xffffff).into(), rgb(0xff9f0a).into()),
            (Kind::Operator, false) => (rgb(0xff9f0a).into(), rgb(0xffffff).into()),
            (Kind::Function, _) => (rgb(0xa5a5a5).into(), rgb(0x1c1c1c).into()),
            (Kind::Number, _) => (rgb(0x333333).into(), rgb(0xffffff).into()),
        };
        let hover_bg = bg.blend(Hsla::white().opacity(0.18));
        let active_bg = bg.blend(Hsla::white().opacity(0.35));

        div()
            .id(id)
            .h(px(64.))
            .when(wide, |d| d.flex_grow().justify_start().pl(px(26.)))
            .when(!wide, |d| d.w(px(64.)).justify_center())
            .flex()
            .items_center()
            .rounded_full()
            .bg(bg)
            .text_color(fg)
            .text_size(px(26.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .active(move |s| s.bg(active_bg))
            .child(label.into())
            .on_click(cx.listener(move |this, _, window, cx| {
                // Keep keyboard focus on the calculator after a mouse click.
                window.focus(&this.focus_handle);
                this.press(key, cx);
            }))
    }
}

impl Render for CalculatorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use Kind::*;
        let clear_label = if self.calc.has_entry() { "C" } else { "AC" };
        let display = self.calc.display().to_string();
        // Shrink long numbers so they fit on one line.
        let font_size = match display.chars().count() {
            0..=7 => 64.,
            8..=9 => 52.,
            10..=12 => 40.,
            _ => 30.,
        };

        let row = || div().flex().flex_row().gap(px(12.));

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .flex()
            .flex_col()
            .justify_end()
            .gap(px(12.))
            .p(px(16.))
            .bg(rgb(0x000000))
            .font_family(".SystemUIFont")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .px(px(8.))
                    .pb(px(8.))
                    .child(
                        div()
                            .h(px(24.))
                            .text_size(px(20.))
                            .text_color(rgb(0x8e8e93))
                            .child(self.calc.history()),
                    )
                    .child(
                        div()
                            .h(px(76.))
                            .flex()
                            .items_end()
                            .text_size(px(font_size))
                            .text_color(rgb(0xffffff))
                            .child(display),
                    ),
            )
            .child(
                row()
                    .child(self.button("clear", clear_label, Key::Clear, Function, false, cx))
                    .child(self.button("neg", "±", Key::Negate, Function, false, cx))
                    .child(self.button("pct", "%", Key::Percent, Function, false, cx))
                    .child(self.button("div", "÷", Key::Op(Op::Div), Operator, false, cx)),
            )
            .child(
                row()
                    .child(self.button("7", "7", Key::Digit(7), Number, false, cx))
                    .child(self.button("8", "8", Key::Digit(8), Number, false, cx))
                    .child(self.button("9", "9", Key::Digit(9), Number, false, cx))
                    .child(self.button("mul", "×", Key::Op(Op::Mul), Operator, false, cx)),
            )
            .child(
                row()
                    .child(self.button("4", "4", Key::Digit(4), Number, false, cx))
                    .child(self.button("5", "5", Key::Digit(5), Number, false, cx))
                    .child(self.button("6", "6", Key::Digit(6), Number, false, cx))
                    .child(self.button("sub", "−", Key::Op(Op::Sub), Operator, false, cx)),
            )
            .child(
                row()
                    .child(self.button("1", "1", Key::Digit(1), Number, false, cx))
                    .child(self.button("2", "2", Key::Digit(2), Number, false, cx))
                    .child(self.button("3", "3", Key::Digit(3), Number, false, cx))
                    .child(self.button("add", "+", Key::Op(Op::Add), Operator, false, cx)),
            )
            .child(
                row()
                    .child(self.button("0", "0", Key::Digit(0), Number, true, cx))
                    .child(self.button("dot", ".", Key::Dot, Number, false, cx))
                    .child(self.button("eq", "=", Key::Equals, Operator, false, cx)),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        // 4 buttons * 64 + 3 gaps * 12 + 2 * 16 padding = 324 wide.
        let bounds = Bounds::centered(None, size(px(324.), px(540.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Calculator".into()),
                    ..Default::default()
                }),
                is_resizable: false,
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let focus_handle = cx.focus_handle();
                    window.focus(&focus_handle);
                    CalculatorView {
                        calc: Calculator::default(),
                        focus_handle,
                    }
                })
            },
        )
        .unwrap();
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
