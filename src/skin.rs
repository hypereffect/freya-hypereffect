//! What the view draws with. The [`StockSkin`] uses Freya's own components in the colors of the
//! theme; implement [`Skin`] to draw some or all of it yourself and hand it to
//! [`HyperView::skin`](crate::HyperView::skin). Every method has the stock drawing as its default,
//! so a skin only writes what it wants to change.
//!
//! A skin draws the controls (buttons, fields, checkboxes, selects, sliders, the bar of tabs),
//! the boxes (cards, notices, badges), text, dividers, progress, and the label and error around a
//! field. The view keeps what they mean (binding them to signals, running the handlers) and the
//! layout (rows, columns, lists, dialogs, images); a skin only gives them a look and calls the
//! handlers it is given.
//!
//! Skin methods are called while the view renders, a varying number of times: they must not use
//! hooks (`use_*`). Reading the theme or other context is fine.

use std::rc::Rc;

use freya::prelude::*;

use crate::view::{Style, palette, txt};

/// The font family of `code` text: monospaced, as the protocol says it is.
pub const MONOSPACE: &str = "monospace";

/// Which kind of button an element asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonVariant {
    /// The main action (`primary` and `success`).
    Primary,
    /// Any other action.
    Secondary,
    /// Quiet, no frame (`plain`).
    Plain,
    /// Destructive (`failure`).
    Danger,
}

pub struct ButtonProps {
    pub label: String,
    pub variant: ButtonVariant,
    pub enabled: bool,
    pub on_press: EventHandler<()>,
}

pub struct CardProps {
    pub title: Option<String>,
    pub children: Vec<Element>,
    pub style: Style,
}

pub struct InputProps {
    /// The text to show.
    pub value: String,
    pub placeholder: String,
    pub multiline: bool,
    /// Hide what is typed.
    pub password: bool,
    pub enabled: bool,
    /// The text, as it is typed.
    pub on_change: EventHandler<String>,
    /// The user is done with the field: the focus left it.
    pub on_commit: EventHandler<()>,
    /// Enter, in a single-line field.
    pub on_submit: EventHandler<String>,
}

pub struct CheckboxProps {
    pub label: String,
    pub checked: bool,
    /// Drawn as a switch rather than a box (the `switch` variant).
    pub switch: bool,
    pub enabled: bool,
    /// Flip it; the view writes the new value.
    pub on_toggle: EventHandler<()>,
    pub style: Style,
}

pub struct ProgressProps {
    pub label: Option<String>,
    /// How far along, from 0 to 1; `None` when it is not known (a spinner).
    pub fraction: Option<f32>,
    pub style: Style,
}

/// Which kind of text a `text` element is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextVariant {
    H1,
    H2,
    H3,
    Body,
    /// Secondary, lower-emphasis text.
    Caption,
    /// Monospaced.
    Code,
}

pub struct TextProps {
    pub text: String,
    pub variant: TextVariant,
}

/// The semantic variant of a notice or a badge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    /// No variant, or one the view does not know.
    Neutral,
    Info,
    Success,
    Warning,
    Failure,
}

impl Tone {
    /// The theme's color for it: its `info`, `success`, `warning` or `error` role, or secondary
    /// text for [`Tone::Neutral`].
    pub fn color(self) -> Color {
        let colors = palette();
        match self {
            Tone::Neutral => colors.text_secondary,
            Tone::Info => colors.info,
            Tone::Success => colors.success,
            Tone::Warning => colors.warning,
            Tone::Failure => colors.error,
        }
    }
}

pub struct NoticeProps {
    pub title: Option<String>,
    pub text: String,
    pub tone: Tone,
    pub style: Style,
}

pub struct BadgeProps {
    pub text: String,
    pub tone: Tone,
}

/// How a `select` asks for its choice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectVariant {
    /// A dropdown (the default).
    Menu,
    /// Every option at once, one under the other.
    Radio,
    /// Every option at once, side by side.
    Segmented,
}

/// One option of a select, or one tab of a bar of tabs.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    /// What is written to the signal (a tab's id).
    pub value: String,
    pub label: String,
}

pub struct SelectProps {
    pub options: Vec<Choice>,
    /// The chosen option's value, if one of the options is chosen.
    pub selected: Option<String>,
    pub variant: SelectVariant,
    pub enabled: bool,
    /// Choose the option with this value; the view writes it.
    pub on_select: EventHandler<String>,
    pub style: Style,
}

pub struct SliderProps {
    /// Where it is, from 0 to 1.
    pub fraction: f64,
    pub enabled: bool,
    /// The user moved it here, from 0 to 1; the view steps it and writes the value.
    pub on_change: EventHandler<f64>,
}

/// The bar of a `tabs` element; the view draws the selected tab under it.
pub struct TabsProps {
    pub tabs: Vec<Choice>,
    /// The id of the tab shown.
    pub selected: String,
    pub enabled: bool,
    /// Show the tab with this id.
    pub on_select: EventHandler<String>,
    pub style: Style,
}

/// A control with what the view writes around it: the control's label and error.
pub struct FieldProps {
    pub label: Option<String>,
    pub error: Option<String>,
    pub control: Element,
}

/// How the view looks.
pub trait Skin {
    fn text(&self, props: TextProps) -> Element {
        stock_text(props)
    }

    fn notice(&self, props: NoticeProps) -> Element {
        stock_notice(props)
    }

    fn badge(&self, props: BadgeProps) -> Element {
        stock_badge(props)
    }

    fn divider(&self) -> Element {
        stock_divider()
    }

    /// The label and error around a field, a select, a slider or a file control.
    fn field(&self, props: FieldProps) -> Element {
        stock_field(props)
    }

    /// The choice itself: its label and error are drawn around it by [`Skin::field`].
    fn select(&self, props: SelectProps) -> Element {
        stock_select(props)
    }

    /// The slider itself: its label and error are drawn around it by [`Skin::field`].
    fn slider(&self, props: SliderProps) -> Element {
        stock_slider(props)
    }

    fn tabs(&self, props: TabsProps) -> Element {
        stock_tabs(props)
    }

    fn button(&self, props: ButtonProps) -> Element {
        stock_button(props)
    }

    fn card(&self, props: CardProps) -> Element {
        stock_card(props)
    }

    /// The field itself: its label and error are drawn around it by [`Skin::field`].
    fn input(&self, props: InputProps) -> Element {
        stock_input(props)
    }

    fn checkbox(&self, props: CheckboxProps) -> Element {
        stock_checkbox(props)
    }

    fn progress(&self, props: ProgressProps) -> Element {
        stock_progress(props)
    }
}

/// Freya's own components, in the colors of the theme.
pub struct StockSkin;

impl Skin for StockSkin {}

/// A skin shared between the view and the app that made it.
pub type SharedSkin = Rc<dyn Skin>;

fn stock_button(props: ButtonProps) -> Element {
    let colors = palette();
    let on = {
        let on_press = props.on_press;
        move |_: Event<PressEventData>| on_press.call(())
    };
    let button = Button::new()
        .enabled(props.enabled)
        .cursor(CursorIcon::Pointer)
        .on_press(on);
    match props.variant {
        ButtonVariant::Primary => button.filled().child(props.label).into_element(),
        ButtonVariant::Danger => button
            .filled()
            .theme_colors(
                ButtonColorsThemePartial::new()
                    .background(colors.error)
                    .hover_background(colors.error.with_a(200)),
            )
            .child(props.label)
            .into_element(),
        ButtonVariant::Plain => button.flat().child(props.label).into_element(),
        ButtonVariant::Secondary => button.outline().child(props.label).into_element(),
    }
}

fn stock_card(props: CardProps) -> Element {
    let colors = palette();
    let style = props.style;
    rect()
        .vertical()
        .width(Size::fill())
        .padding(style.space_medium)
        .spacing(style.space_medium)
        .corner_radius(style.radius)
        .background(colors.surface_secondary)
        .map(props.title, |el, title| {
            el.child(txt(title, 18., colors.text_primary, FontWeight::BOLD))
        })
        .children(props.children)
        .into_element()
}

fn stock_input(props: InputProps) -> Element {
    StockInput(Rc::new(props)).into_element()
}

/// Freya's field, which also tells when the focus leaves it.
#[derive(Clone)]
struct StockInput(Rc<InputProps>);

impl PartialEq for StockInput {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&*self.0, &*other.0);
        a.value == b.value
            && a.placeholder == b.placeholder
            && a.multiline == b.multiline
            && a.password == b.password
            && a.enabled == b.enabled
            && a.on_change == b.on_change
            && a.on_commit == b.on_commit
            && a.on_submit == b.on_submit
    }
}

impl Component for StockInput {
    fn render(&self) -> impl IntoElement {
        let props = &*self.0;
        let a11y_id = use_a11y();
        let focus = use_focus(a11y_id);
        let mut was_focused = use_state(|| false);
        let on_commit = use_reactive(&props.on_commit);
        use_side_effect(move || {
            let focused = focus().is_focused();
            if *was_focused.peek() && !focused {
                on_commit.peek().call(());
            }
            if *was_focused.peek() != focused {
                was_focused.set(focused);
            }
        });

        let on_submit = props.on_submit.clone();
        Input::new(WritableSetter::new(
            props.value.clone(),
            props.on_change.clone(),
        ))
        .a11y_id(a11y_id)
        .placeholder(props.placeholder.clone())
        .multiline(props.multiline)
        .mode(if props.password {
            InputMode::new_password()
        } else {
            InputMode::Shown
        })
        .enabled(props.enabled)
        .maybe(!props.multiline, |input| {
            input.on_submit(move |text: String| on_submit.call(text))
        })
        .width(Size::fill())
    }
}

fn stock_checkbox(props: CheckboxProps) -> Element {
    let colors = palette();
    let CheckboxProps {
        label,
        checked,
        switch,
        enabled,
        on_toggle,
        style,
    } = props;
    let mark: Element = if switch {
        // the switch takes the press itself
        let on_toggle = on_toggle.clone();
        Switch::new(WritableSetter::new(checked, move |_| on_toggle.call(())))
            .enabled(enabled)
            .cursor(CursorIcon::Pointer)
            .into()
    } else {
        Checkbox::new().selected(checked).into()
    };
    rect()
        .horizontal()
        .spacing(style.space_medium)
        .cross_align(Alignment::Center)
        .maybe(!enabled, |el| el.opacity(0.45))
        .a11y_role(if switch {
            AccessibilityRole::Switch
        } else {
            AccessibilityRole::CheckBox
        })
        .a11y_focusable(enabled && !switch)
        // all of the row, label included, ticks a box
        .maybe(enabled && !switch, |el| {
            el.on_press(move |_: Event<PressEventData>| on_toggle.call(()))
        })
        .child(mark)
        .maybe(!label.is_empty(), |el| {
            el.child(txt(label, 15., colors.text_primary, FontWeight::NORMAL))
        })
        .into_element()
}

fn stock_progress(props: ProgressProps) -> Element {
    let colors = palette();
    let bar: Element = match props.fraction {
        Some(fraction) => {
            let percent = fraction.clamp(0., 1.) * 100.;
            rect()
                .horizontal()
                .width(Size::fill())
                .content(Content::flex())
                .cross_align(Alignment::Center)
                .spacing(props.style.space_medium)
                .child(
                    // Freya's bar takes 0 to 100 and prints it with decimals; the view prints
                    // the whole percent itself.
                    ProgressBar::new(percent)
                        .show_progress(false)
                        .width(Size::flex(1.)),
                )
                .child(txt(
                    format!("{}%", percent.round()),
                    13.,
                    colors.text_secondary,
                    FontWeight::NORMAL,
                ))
                .into_element()
        }
        None => CircularLoader::new().size(28.).into_element(),
    };
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(props.style.space_small)
        .map(props.label, |el, label| {
            el.child(txt(label, 13., colors.text_secondary, FontWeight::NORMAL))
        })
        .child(bar)
        .into_element()
}

fn stock_text(props: TextProps) -> Element {
    let colors = palette();
    let TextProps { text, variant } = props;
    let selectable = |size, weight, color| {
        SelectableText::new()
            .span(text.clone())
            .font_size(size)
            .font_weight(weight)
            .color(color)
            .width(Size::fill())
    };
    // Headings, captions and code can be selected and copied; body text stays a label.
    match variant {
        TextVariant::H1 => selectable(24., FontWeight::BOLD, colors.text_primary).into_element(),
        TextVariant::H2 => selectable(18., FontWeight::BOLD, colors.text_primary).into_element(),
        TextVariant::H3 => selectable(16., FontWeight::BOLD, colors.text_primary).into_element(),
        TextVariant::Caption => {
            selectable(12., FontWeight::NORMAL, colors.text_secondary).into_element()
        }
        TextVariant::Code => selectable(13., FontWeight::NORMAL, colors.text_primary)
            .font_family(MONOSPACE)
            .into_element(),
        TextVariant::Body => txt(text, 15., colors.text_primary, FontWeight::NORMAL)
            .width(Size::fill())
            .into_element(),
    }
}

fn stock_notice(props: NoticeProps) -> Element {
    let color = props.tone.color();
    rect()
        .width(Size::fill())
        .corner_radius(props.style.radius)
        .background(color.with_a(40))
        .padding(props.style.space_medium)
        .spacing(2.)
        .map(props.title, |el, title| {
            el.child(txt(title, 15., color, FontWeight::SEMI_BOLD))
        })
        .child(txt(props.text, 13., color, FontWeight::NORMAL))
        .into_element()
}

fn stock_badge(props: BadgeProps) -> Element {
    let color = props.tone.color();
    rect()
        .padding((3., 8.))
        .corner_radius(99.)
        .background(color.with_a(40))
        .child(txt(props.text, 11., color, FontWeight::BOLD))
        .into_element()
}

fn stock_divider() -> Element {
    rect()
        .width(Size::fill())
        .height(Size::px(1.))
        .background(palette().border)
        .into_element()
}

fn stock_field(props: FieldProps) -> Element {
    let colors = palette();
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(2.)
        .map(props.label, |el, label| {
            el.child(txt(label, 13., colors.text_secondary, FontWeight::MEDIUM))
        })
        .child(props.control)
        .map(props.error, |el, error| {
            el.child(txt(error, 12., colors.error, FontWeight::NORMAL))
        })
        .into_element()
}

fn stock_select(props: SelectProps) -> Element {
    let colors = palette();
    let SelectProps {
        options,
        selected,
        variant,
        enabled,
        on_select,
        style,
    } = props;
    let is = |value: &str| selected.as_deref() == Some(value);
    let pick = |value: &str| {
        let (value, on_select) = (value.to_owned(), on_select.clone());
        move |_: Event<PressEventData>| on_select.call(value.clone())
    };
    match variant {
        SelectVariant::Radio => rect()
            .vertical()
            .width(Size::fill())
            .spacing(style.space_small)
            .children(options.iter().map(|option| {
                radio_row(
                    option.label.clone(),
                    is(&option.value),
                    enabled,
                    pick(&option.value),
                )
            }))
            .into_element(),
        SelectVariant::Segmented => SegmentedButton::new()
            .children(options.iter().map(|option| {
                ButtonSegment::new()
                    .key(&option.value)
                    .selected(is(&option.value))
                    .enabled(enabled)
                    .cursor(CursorIcon::Pointer)
                    .on_press(pick(&option.value))
                    .child(option.label.clone())
                    .into_element()
            }))
            .into_element(),
        SelectVariant::Menu => {
            let shown = options
                .iter()
                .find(|option| is(&option.value))
                .map_or("Choose…".to_string(), |option| option.label.clone());
            if !enabled {
                return Button::new()
                    .outline()
                    .enabled(false)
                    .child(shown)
                    .into_element();
            }
            if options.len() > MANY_OPTIONS {
                return StockPicker {
                    options: Rc::new(options),
                    shown,
                    selected,
                    on_select,
                    style,
                }
                .into_element();
            }
            Select::new()
                .selected_item(txt(shown, 15., colors.text_primary, FontWeight::NORMAL))
                .children(options.iter().map(|option| {
                    MenuItem::new()
                        .selected(is(&option.value))
                        .on_press(pick(&option.value))
                        .child(txt(
                            option.label.clone(),
                            15.,
                            colors.text_primary,
                            FontWeight::NORMAL,
                        ))
                        .into_element()
                }))
                .into_element()
        }
    }
}

/// How many options a menu select has past which it's picked by typing to find one.
const MANY_OPTIONS: usize = 12;
/// How many options a [`StockPicker`] shows at once, the rest scrolled to.
const PICKER_ROWS: usize = 8;
const PICKER_ROW: f32 = 32.;

/// A box that opens to a field that filters the options as it's typed in, over a list that only
/// builds the rows in sight.
#[derive(PartialEq)]
struct StockPicker {
    options: Rc<Vec<Choice>>,
    shown: String,
    selected: Option<String>,
    on_select: EventHandler<String>,
    style: Style,
}

impl Component for StockPicker {
    fn render(&self) -> impl IntoElement {
        let colors = palette();
        let style = self.style;
        let mut open = use_state(|| false);
        let mut filter = use_state(String::new);
        let head = rect()
            .horizontal()
            .width(Size::fill())
            .content(Content::flex())
            .padding((8., 10.))
            .background(colors.surface_secondary)
            .border(Border::new().fill(colors.border).width(1.))
            .corner_radius(style.radius)
            .cursor(CursorIcon::Pointer)
            .a11y_role(AccessibilityRole::ComboBox)
            .a11y_focusable(true)
            .on_press(move |_: Event<PressEventData>| open.toggle())
            .child(
                txt(
                    self.shown.clone(),
                    15.,
                    colors.text_primary,
                    FontWeight::NORMAL,
                )
                .width(Size::flex(1.))
                .max_lines(1),
            )
            .child(txt(
                if open() { "▴" } else { "▾" },
                15.,
                colors.text_secondary,
                FontWeight::NORMAL,
            ));
        if !open() {
            return rect().width(Size::fill()).child(head);
        }
        let typed = filter.read().trim().to_lowercase();
        let matching: Vec<usize> = (self.options.iter().enumerate())
            .filter(|(_, option)| {
                typed.is_empty()
                    || option.label.to_lowercase().contains(&typed)
                    || option.value.to_lowercase().contains(&typed)
            })
            .map(|(i, _)| i)
            .collect();
        let count = match matching.len() {
            n if n == self.options.len() => format!("{n} to choose from"),
            n => format!("{n} of {}", self.options.len()),
        };
        let height = PICKER_ROW * matching.len().clamp(1, PICKER_ROWS) as f32;
        let length = matching.len();
        let data = (
            self.options.clone(),
            Rc::new(matching),
            self.selected.clone(),
            self.on_select.clone(),
        );
        let list = VirtualScrollView::new_with_data(
            data,
            move |item, (options, matching, selected, on_select)| {
                let option = &options[matching[item.index]];
                let (value, on_select) = (option.value.clone(), on_select.clone());
                rect()
                    .key(item.index)
                    .width(Size::fill())
                    .height(Size::px(item.size))
                    .main_align(Alignment::center())
                    .padding((0., 10.))
                    .cursor(CursorIcon::Pointer)
                    .a11y_role(AccessibilityRole::ListBoxOption)
                    .background(if selected.as_deref() == Some(option.value.as_str()) {
                        colors.surface_tertiary
                    } else {
                        Color::TRANSPARENT
                    })
                    .on_press(move |_: Event<PressEventData>| {
                        on_select.call(value.clone());
                        filter.set(String::new());
                        open.set(false);
                    })
                    .child(
                        txt(
                            option.label.clone(),
                            15.,
                            colors.text_primary,
                            FontWeight::NORMAL,
                        )
                        .max_lines(1),
                    )
                    .into_element()
            },
        )
        .length(length)
        .item_size(PICKER_ROW)
        .height(Size::px(height));
        rect()
            .width(Size::fill())
            .spacing(style.space_small)
            .child(head)
            .child(
                Input::new(filter)
                    .placeholder("Type to find one")
                    .width(Size::fill()),
            )
            .child(txt(count, 12., colors.text_secondary, FontWeight::NORMAL))
            .child(list)
    }
}

/// One option of a set of which one is chosen, all of the row pressable.
fn radio_row(
    text: String,
    selected: bool,
    enabled: bool,
    on: impl FnMut(Event<PressEventData>) + 'static,
) -> Element {
    let colors = palette();
    rect()
        .horizontal()
        .spacing(10.)
        .cross_align(Alignment::Center)
        .maybe(!enabled, |el| el.opacity(0.45))
        .a11y_role(AccessibilityRole::RadioButton)
        .a11y_focusable(enabled)
        .maybe(enabled, |el| el.on_press(on))
        .child(RadioItem::new().selected(selected))
        .child(txt(text, 15., colors.text_primary, FontWeight::NORMAL))
        .into_element()
}

fn stock_slider(props: SliderProps) -> Element {
    let on_change = props.on_change;
    // Freya's slider goes from 0 to 100
    Slider::new(move |percent: f64| on_change.call(percent / 100.))
        .value(props.fraction.clamp(0., 1.) * 100.)
        .enabled(props.enabled)
        .size(Size::fill())
        .into_element()
}

fn stock_tabs(props: TabsProps) -> Element {
    let TabsProps {
        tabs,
        selected,
        enabled,
        on_select,
        style,
    } = props;
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::wrap_spacing(style.space_small))
        .spacing(style.space_small)
        .children(tabs.into_iter().map(|tab| {
            let current = tab.value == selected;
            let on_select = on_select.clone();
            let button = Button::new()
                .enabled(enabled)
                .cursor(CursorIcon::Pointer)
                .on_press(move |_: Event<PressEventData>| on_select.call(tab.value.clone()));
            if current {
                button.filled().child(tab.label).into_element()
            } else {
                button.outline().child(tab.label).into_element()
            }
        }))
        .into_element()
}
