//! First run: Welcome → Who builds (and answers) → Purpose → Done. Four short screens, all
//! skippable. Making something needs a builder, so that's what the AI step sets up first.

use crate::i18n::tr;
use crate::state::FirstRunStep;
use crate::theme::{self, Tokens};
use crate::{CraftApp, icons, widgets};
use craft_anything_ai::{BackendKind, Detected};
use craft_anything_engine::Mode;
use egui::{Align2, RichText, Ui, Vec2};

pub fn show(app: &mut CraftApp, ui: &mut Ui) {
    let step = app.state.first_run;
    let (full, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
    let footer_height = (theme::space::XXL + theme::space::LG).min(full.height());
    let split = full.bottom() - footer_height;
    let body = egui::Rect::from_min_max(full.min, egui::pos2(full.right(), split));
    let footer = egui::Rect::from_min_max(egui::pos2(full.left(), split), full.max);

    // Reserve the footer first. Only the column inside the full-width scroller is centred, so
    // its bar belongs at the edge of the window, not at the edge of the column.
    let mut scroll_ui = ui.new_child(egui::UiBuilder::new().id_salt("first-run-body").max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
    scroll_ui.set_clip_rect(ui.clip_rect().intersect(body));
    egui::ScrollArea::vertical().id_salt(step.index()).auto_shrink([false, false]).max_height(body.height()).min_scrolled_height(0.0).show(
        &mut scroll_ui,
        |ui| {
            ui.add_space(((body.height() - 500.0) / 2.0).clamp(theme::space::SM, theme::space::XXL));
            let mut column = ui.available_rect_before_wrap();
            let width = (column.width() - 2.0 * theme::space::LG).clamp(1.0, 640.0);
            let center = column.center().x;
            column.min.x = center - width / 2.0;
            column.max.x = center + width / 2.0;
            ui.scope_builder(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
                ui.set_width(width);
                match step {
                    FirstRunStep::Welcome => welcome(app, ui),
                    FirstRunStep::Brain => brain(app, ui),
                    FirstRunStep::Purpose => purpose(app, ui, width),
                    FirstRunStep::Done => done(app, ui),
                }
            });
            ui.add_space(theme::space::MD);
        },
    );

    show_footer(app, ui, footer, step);
}

fn show_footer(app: &mut CraftApp, ui: &mut Ui, footer: egui::Rect, step: FirstRunStep) {
    let t = Tokens::get(ui.ctx());
    let sep = egui::Rect::from_min_size(footer.min, Vec2::new(footer.width(), 1.0));
    ui.painter().rect_filled(sep, 0.0, t.separator);
    let row = footer.shrink2(egui::vec2(theme::space::LG.min(footer.width() / 4.0), theme::space::XS.min(footer.height() / 2.0)));
    let (mut progress_left, mut progress_right) = (row.left(), row.right());
    let navigation = match step {
        FirstRunStep::Brain => Some((FirstRunStep::Welcome, FirstRunStep::Purpose)),
        FirstRunStep::Purpose => Some((FirstRunStep::Brain, FirstRunStep::Done)),
        FirstRunStep::Welcome | FirstRunStep::Done => None,
    };
    if let Some((prev, next)) = navigation {
        let mut back_ui = ui.new_child(egui::UiBuilder::new().id_salt("first-run-back").max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let back = widgets::secondary(&mut back_ui, None, "Back");
        progress_left = back.rect.right() + theme::space::SM;
        if back.clicked() {
            app.state.first_run = prev;
        }
        let mut next_ui = ui.new_child(egui::UiBuilder::new().id_salt("first-run-next").max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center)));
        let next_button = widgets::primary(&mut next_ui, "Continue");
        progress_right = next_button.rect.left() - theme::space::SM;
        if next_button.clicked() {
            app.state.first_run = next;
        }
    }

    // Center: 4 segmented progress bars + "02 / 04   AI Setup"
    let names = ["Welcome", "AI Setup", "Purpose", "Ready"];
    let label = format!("{:02} / 04   {}", step.index() + 1, tr(names[step.index()]));
    let g = widgets::label_galley(ui, &label, theme::LABEL, t.text_dim);
    let bar_w: f32 = 34.0;
    let bar_h: f32 = 3.0;
    let gap: f32 = 6.0;
    let bars_total_w = 4.0 * bar_w + 3.0 * gap;
    let center_w = bars_total_w.max(g.size().x);
    let center_left = row.center().x - center_w / 2.0;
    let center_right = row.center().x + center_w / 2.0;
    if center_left >= progress_left && center_right <= progress_right {
        let bars_x = row.center().x - bars_total_w / 2.0;
        let bars_y = row.center().y - 8.0;
        let active_col = if t.dark() { t.accent } else { t.text };
        for i in 0..4 {
            let x = bars_x + (i as f32) * (bar_w + gap);
            let bar_rect = egui::Rect::from_min_size(egui::pos2(x, bars_y), Vec2::new(bar_w, bar_h));
            let col = if i <= step.index() { active_col } else { t.separator };
            ui.painter().rect_filled(bar_rect, 1.5, col);
        }
        let label_rect = egui::Rect::from_center_size(egui::pos2(row.center().x, row.center().y + 7.0), g.size());
        ui.painter().galley_with_override_text_color(label_rect.min, g, t.text_dim);
    }
}

fn welcome(app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    ui.add(crate::app_icon(132.0));
    ui.add_space(theme::space::XL);
    ui.label(theme::heading(tr("Craft Anything"), theme::TITLE));
    ui.add_space(theme::space::SM);
    ui.label(RichText::new(tr("Find out how any software works, then craft your own.")).size(theme::LEAD).color(t.text_dim));
    ui.add_space(theme::space::XXL);
    let width = ui.available_width();
    let card = 270.0;
    let gap = theme::space::LG;
    let mut choices = |ui: &mut Ui, card_width| {
        if choice_card(ui, card_width, "graduation-cap", "I'm new to this", "Plain words, big buttons, and I'll explain everything.").clicked() {
            app.settings.mode = Mode::Beginner;
            app.state.first_run = FirstRunStep::Brain;
        }
        ui.add_space(gap);
        if choice_card(ui, card_width, "terminal", "Show me everything", "Every tool as well: a workbench with functions, bytes, references and evidence.")
            .clicked()
        {
            app.settings.mode = Mode::Experienced;
            app.state.first_run = FirstRunStep::Brain;
        }
    };
    if width >= card * 2.0 + gap {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space((width - card * 2.0 - gap) / 2.0);
            choices(ui, card);
        });
    } else {
        choices(ui, card.min(width));
    }
    ui.add_space(theme::space::XL);
    if widgets::link(ui, "Skip setup").on_hover_text(tr("Start with Simple mode; you can set up AI later in Settings.")).clicked() {
        app.finish_first_run();
    }
}

fn choice_card(ui: &mut Ui, w: f32, icon: &str, title: &str, blurb: &str) -> egui::Response {
    widgets::big_card(ui, Vec2::new(w, 200.0), icon, title, blurb, None)
}

fn header(ui: &mut Ui, title: &str, sub: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(theme::heading(tr(title), theme::TITLE));
    ui.add_space(theme::space::XS);
    ui.label(RichText::new(tr(sub)).size(theme::BODY).color(t.text_dim));
    ui.add_space(theme::space::XL);
}

fn brain(app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());

    // Step pill badge
    egui::Frame::new()
        .fill(t.raised)
        .stroke(egui::Stroke::new(1.0, t.card_border))
        .corner_radius(egui::CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(tr("Step 2 of 4 · AI Setup")).size(theme::SMALL).color(t.text_dim));
        });
    ui.add_space(theme::space::MD);

    header(
        ui,
        "Who builds what you make",
        "A coding agent such as Claude Code builds it, and an AI answers your questions in plain words.\nChange this any time in Settings → AI.",
    );

    // A host from ~/.ssh/config isn't an AI on this computer; it is added in Settings → AI, where
    // its remote command can be given and checked.
    let detected: Vec<Detected> =
        app.detected.clone().unwrap_or_default().into_iter().filter(|d| d.suggestion.ssh_host.as_deref().is_none_or(|h| h.trim().is_empty())).collect();
    let (providers_count, harnesses_count) = crate::detect_tabs::counts(&detected);
    let mut tab = crate::detect_tabs::resolve(app.state.detect_tab, providers_count, harnesses_count);
    if tab == crate::detect_tabs::DetectTab::Custom {
        tab = crate::detect_tabs::DetectTab::Providers;
    }

    // Segmented tab bar (left) + active status pill (right)
    ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
        egui::Frame::new()
            .fill(t.raised)
            .corner_radius(t.r())
            .inner_margin(egui::Margin::same(3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (candidate, label, count) in [
                        (crate::detect_tabs::DetectTab::Providers, "Providers", providers_count),
                        (crate::detect_tabs::DetectTab::Harnesses, "Harnesses", harnesses_count),
                    ] {
                        let active = tab == candidate;
                        let text = RichText::new(format!("{} ({count})", tr(label)))
                            .size(theme::SMALL)
                            .color(if active { t.text } else { t.text_dim });
                        let text = if active { text.strong() } else { text };
                        let btn = egui::Button::new(text)
                            .fill(if active { t.field } else { egui::Color32::TRANSPARENT })
                            .stroke(if active { egui::Stroke::new(1.0, t.card_border) } else { egui::Stroke::NONE })
                            .corner_radius(t.r_sm())
                            .min_size(Vec2::new(0.0, 26.0));
                        if ui.add(btn).clicked() {
                            app.state.detect_tab = Some(candidate);
                            tab = candidate;
                        }
                    }
                });
            });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let active_name = app.default_builder().or_else(|| app.state.backend.clone());
            let (bg, border, dot, text_col, label) = if let Some(name) = active_name {
                let bg = if t.dark() { egui::Color32::from_rgba_unmultiplied(0x12, 0x75, 0x36, 40) } else { egui::Color32::from_rgb(0xe8, 0xf5, 0xeb) };
                let border = if t.dark() { t.success } else { egui::Color32::from_rgb(0xc8, 0xe6, 0xcf) };
                (bg, border, t.success, t.success, format!("{name} active"))
            } else if app.detecting {
                (t.raised, t.card_border, t.accent, t.text_dim, tr("Looking for AI…"))
            } else {
                (t.raised, t.card_border, t.text_faint, t.text_dim, tr("No AI active"))
            };
            egui::Frame::new()
                .fill(bg)
                .stroke(egui::Stroke::new(1.0, border))
                .corner_radius(egui::CornerRadius::same(255))
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 3.2, dot);
                        ui.label(RichText::new(label).size(theme::SMALL).color(text_col));
                    });
                });
        });
    });

    if app.detecting {
        ui.add_space(theme::space::XS);
        ui.horizontal(|ui| {
            ui.add(crate::widgets::Spinner::new().color(t.accent));
            ui.label(RichText::new(tr("Looking for AI on this computer…")).color(t.text_dim));
        });
    }

    ui.add_space(theme::space::SM);

    let mut shown = 0;
    for d in detected.iter().filter(|d| crate::detect_tabs::tab_of(d) == tab) {
        brain_card(app, ui, d);
        ui.add_space(theme::space::SM);
        shown += 1;
    }
    if !app.detecting && shown == 0 && !detected.is_empty() {
        ui.label(RichText::new(tr("Nothing of this kind was found.")).color(t.text_faint));
        ui.add_space(theme::space::SM);
    }
    if !app.detecting && detected.is_empty() && app.backends.is_empty() {
        widgets::card(&t).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                icons::show(ui, "radar", theme::icon::XL, t.text_faint);
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("We didn't find an AI on this computer yet")).font(theme::medium(theme::BODY)));
                    ui.label(RichText::new(tr("You can add a Claude, ChatGPT or OpenRouter key, a local model (llama.cpp, LM Studio) or an agent you already use below.")).color(t.text_dim));
                });
            });
        });
        ui.add_space(theme::space::SM);
    }

    // Inline "Add an AI by its address" card
    add_by_address_card(app, ui);

    ui.add_space(theme::space::MD);

    // "No AI for now"
    let none_on = app.state.backend.is_none();
    let r = option_row(ui, "circle-stop", "No AI for now", "The built-in engines still show you everything they find.", none_on);
    if r.clicked() {
        app.choose_backend(None);
        app.state.first_run = FirstRunStep::Purpose;
    }
}

fn add_by_address_card(app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    app.server_form.service = 0;
    let mut do_add = false;
    let mut do_stop = None;

    egui::Frame::new()
        .fill(t.raised)
        .stroke(egui::Stroke::new(1.0, t.card_border))
        .corner_radius(t.r_lg())
        .inner_margin(theme::pad::CARD)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(theme::heading(tr("Add an AI by its address"), theme::CARD));
                ui.add_space(2.0);
                ui.label(
                    RichText::new(tr("Ollama or LM Studio on another computer, or any service that speaks the OpenAI API."))
                        .size(theme::SMALL)
                        .color(t.text_dim),
                );
                ui.add_space(theme::space::SM);

                let total_w = ui.available_width();
                let gap = theme::space::SM;
                let left_w = (total_w * 0.31).clamp(110.0, 175.0);
                let right_w = (total_w - left_w - gap).max(120.0);

                // Row 1: Name + Server address
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let r_name = ui.add(
                        egui::TextEdit::singleline(&mut app.server_form.name)
                            .hint_text(tr("Name, e.g. Studio ..."))
                            .desired_width(left_w)
                            .frame(widgets::text_field_frame_compact(&t)),
                    );
                    widgets::named(r_name, "AI name");

                    let r_addr = ui.add(
                        egui::TextEdit::singleline(&mut app.server_form.address)
                            .hint_text(tr("Server address, e.g. http://192.168.1.20:11434/v1"))
                            .desired_width(right_w)
                            .frame(widgets::text_field_frame_compact(&t)),
                    );
                    widgets::named(r_addr, "Server address");
                });

                ui.add_space(theme::space::XS);

                // Row 2: Model (optional) + API key (optional) + "+ Add"
                let add_w = 78.0;
                let key_w = (total_w - left_w - add_w - gap * 2.0).max(90.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let r_model = ui.add(
                        egui::TextEdit::singleline(&mut app.server_form.choice.typed_model)
                            .hint_text(tr("Model (optional)"))
                            .desired_width(left_w)
                            .frame(widgets::text_field_frame_compact(&t)),
                    );
                    widgets::named(r_model, "Model");

                    let key_before = app.server_form.key.clone();
                    let r_key = ui.add(
                        egui::TextEdit::singleline(&mut app.server_form.key)
                            .password(true)
                            .hint_text(tr("API key (optional)"))
                            .desired_width(key_w)
                            .frame(widgets::text_field_frame_compact(&t)),
                    );
                    widgets::named(r_key, "API key");
                    if app.server_form.key != key_before {
                        app.server_form.key_address = app.server_form.address.clone();
                    }

                    let ready = !app.server_form.name.trim().is_empty() && !app.server_form.address.trim().is_empty();
                    let addable = ready && app.server_form.connecting.is_none();
                    let add_btn = egui::Button::new(RichText::new(tr("+  Add")).size(theme::SMALL).strong().color(t.on_accent))
                        .fill(if t.dark() { t.accent } else { t.text })
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(t.r_sm())
                        .min_size(Vec2::new(add_w, 30.0));
                    if ui.add_enabled(addable, add_btn).clicked() && addable {
                        do_add = true;
                    }
                });

                if let Some((job, name, started)) = &app.server_form.connecting {
                    ui.add_space(theme::space::XS);
                    let seconds = started.elapsed().as_secs().to_string();
                    ui.horizontal(|ui| {
                        ui.add(widgets::Spinner::new().size(theme::CAPTION).color(t.accent));
                        ui.label(
                            RichText::new(crate::i18n::trf("Connecting to {name}… {seconds} s", &[("name", name), ("seconds", &seconds)]))
                                .color(t.text_dim)
                                .size(theme::CAPTION),
                        );
                        if widgets::secondary(ui, Some("x"), "Stop").clicked() {
                            do_stop = Some(*job);
                        }
                    });
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                }
            });
        });

    if let Some(job) = do_stop {
        app.jobs.cancel(job);
    }
    if do_add {
        app.add_server();
    }
}

fn kind_icon(k: BackendKind) -> &'static str {
    match k {
        BackendKind::Anthropic | BackendKind::Openai | BackendKind::Openrouter | BackendKind::Gemini => "key-round",
        BackendKind::OpenaiCompatible => "server",
        BackendKind::AgentCli => "terminal",
    }
}

fn brain_card(app: &mut CraftApp, ui: &mut Ui, d: &Detected) {
    let t = Tokens::get(ui.ctx());
    let name = d.suggestion.name.clone();
    let on = app.state.backend.as_ref() == Some(&name);
    let configured = app.backends.iter().any(|b| b.name == name);
    let selected_fill = if t.dark() { t.accent_soft } else { egui::Color32::from_rgb(0xf5, 0xec, 0xe5) };
    let selected_border = if t.dark() { t.accent } else { t.text };
    let frame = egui::Frame::new()
        .fill(if on { selected_fill } else { t.card })
        .stroke(egui::Stroke::new(if on { 1.5 } else { 1.0 }, if on { selected_border } else { t.card_border }))
        .corner_radius(t.r_lg())
        .inner_margin(theme::pad::CARD);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 42.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Allocate the translated action first. A long detection reason must never take
            // the space that makes the action visible and clickable.
            if on {
                let pill_fill = if t.dark() { t.accent } else { t.text };
                let btn = egui::Button::new(RichText::new(tr("Selected")).size(theme::SMALL).strong().color(t.on_accent))
                    .fill(pill_fill)
                    .stroke(egui::Stroke::NONE)
                    .corner_radius(t.r_sm())
                    .min_size(Vec2::new(82.0, 28.0));
                ui.add(btn);
            } else if configured {
                if widgets::secondary(ui, None, "Use this").clicked() {
                    app.choose_backend(Some(name.clone()));
                }
            } else if !d.needs_key && widgets::secondary(ui, None, "Use this").clicked() {
                app.add_backend(d.suggestion.clone(), None);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_width(ui.available_width());
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                let badge_border = if on { selected_border } else { t.card_border };
                ui.painter().rect(rect, t.radius, t.field, egui::Stroke::new(1.2, badge_border), egui::StrokeKind::Inside);
                icons::paint(ui, rect, kind_icon(d.suggestion.kind), theme::icon::LG, if on { t.text } else { t.icon });
                ui.add_space(theme::space::XS);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(theme::heading(&name, theme::CARD)).truncate());
                    ui.add(egui::Label::new(RichText::new(&d.reason).monospace().color(t.text_dim).size(theme::SMALL)).truncate())
                        .on_hover_text(d.reason.as_str());
                });
            });
        });
        // Hosted API providers accept a pasted key even when the environment already has one, so a
        // different key can be stored without editing environment variables (#1358).
        if crate::detect_tabs::can_paste_key(d) && !configured {
            ui.add_space(theme::space::SM);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let width = ui.available_width();
                crate::settings_ui::key_controls(
                    app,
                    ui,
                    d,
                    crate::settings_ui::KeyCard { hint: "Paste your API key (kept in your system keychain)", width, compact: false, connect: "Connect" },
                );
            });
        }
    });
}

fn option_row(ui: &mut Ui, icon: &str, title: &str, sub: &str, on: bool) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 60.0), egui::Sense::click());
    let h = widgets::hover_t(ui, &resp);
    let fill = if on { t.accent_soft } else { theme::mix(t.card, t.raised, h) };
    let stroke = if on { egui::Stroke::new(1.5, t.accent) } else { egui::Stroke::new(1.0, theme::mix(t.card_border, t.field_border, h)) };
    ui.painter().rect(rect, t.radius_lg, fill, stroke, egui::StrokeKind::Inside);
    let ir = egui::Rect::from_min_size(rect.min + Vec2::new(14.0, 12.0), Vec2::splat(36.0));
    ui.painter().rect(ir, t.radius, t.field, egui::Stroke::new(1.0, t.card_border), egui::StrokeKind::Inside);
    icons::paint(ui, ir, icon, theme::icon::LG, if on { t.accent_ink } else { t.icon });
    ui.painter().text(egui::pos2(ir.right() + 14.0, rect.top() + 12.0), Align2::LEFT_TOP, tr(title), theme::semibold(theme::BODY), t.text);
    ui.painter().text(egui::pos2(ir.right() + 14.0, rect.top() + 33.0), Align2::LEFT_TOP, tr(sub), egui::FontId::proportional(theme::SMALL), t.text_dim);
    let radio_center = egui::pos2(rect.right() - 24.0, rect.center().y);
    if on {
        ui.painter().circle_stroke(radio_center, 8.0, egui::Stroke::new(1.8, t.accent));
        ui.painter().circle_filled(radio_center, 4.2, t.accent);
    } else {
        ui.painter().circle_stroke(radio_center, 8.0, egui::Stroke::new(1.3, t.card_border));
    }
    widgets::focus_ring(ui, &resp, rect);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tr(title)));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn purpose(app: &mut CraftApp, ui: &mut Ui, width: f32) {
    let t = Tokens::get(ui.ctx());
    header(ui, "What brings you here?", "One line, in plain words. It stays on this computer and is never sent anywhere.");
    ui.allocate_ui(Vec2::new(width, 400.0), |ui| {
        for (p, title, sub) in crate::state::purposes() {
            let on = app.state.purpose == p;
            if option_row(ui, purpose_icon(p), title, sub, on).clicked() {
                app.state.purpose = p;
            }
            ui.add_space(theme::space::SM);
        }
    });
    ui.add_space(theme::space::XS);
    // Shown, not a hover tip in link colour: a click on it did nothing and read as broken (#71).
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.label(RichText::new(tr("Why we ask")).size(theme::SMALL).color(t.text_dim).strong());
        ui.label(RichText::new(tr(
            "Looking inside software you own or are allowed to examine is normal and often protected (learning, compatibility, security). Saying why helps you keep to it; it stays on this computer.",
        ))
        .size(theme::SMALL)
        .color(t.text_dim));
    });
}

fn purpose_icon(p: craft_anything_engine::project::Purpose) -> &'static str {
    use craft_anything_engine::project::Purpose::*;
    match p {
        OwnOrAuthorized => "user",
        Education => "graduation-cap",
        Interoperability => "link",
        Security => "shield-check",
        Preservation => "history",
    }
}

fn done(app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), egui::Sense::hover());
    ui.painter().rect(rect, rect.width() / 2.0, t.accent_soft, egui::Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    icons::paint(ui, rect, "check", theme::icon::XXL, t.accent);
    ui.add_space(theme::space::LG);
    ui.label(theme::heading(tr("You're all set"), theme::TITLE));
    ui.add_space(theme::space::SM);
    let brain = app.state.backend.clone().unwrap_or_else(|| tr("the built-in engines"));
    let builds = match app.default_builder() {
        Some(b) => crate::i18n::trf("{name} builds what you make; answers come from {brain}.", &[("name", &b), ("brain", &brain)]),
        None => crate::i18n::trf("Answers come from {brain}. To build, set up a coding agent in Settings → AI.", &[("brain", &brain)]),
    };
    ui.label(RichText::new(builds).size(theme::BODY).color(t.text_dim));
    ui.add_space(theme::space::SM);
    ui.label(
        RichText::new(tr(
            "Say what you want to make, or drop an app or file on the window to look inside it. Everything runs in Clean room mode unless you switch on Deep.",
        ))
        .size(theme::BODY)
        .color(t.text_dim),
    );
    ui.add_space(theme::space::XXL);
    if widgets::primary_icon(ui, Some("rocket"), "Let's go", true).clicked() {
        app.finish_first_run();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_anything_ai::BackendConfig;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn synthetic_reason() -> String {
        // Synthetic Windows path assembled from test literals, not from a real user or installation.
        format!(r"C:\StartGuideFixtures\{}\fixture-agent.exe", ["long-synthetic-folder"; 16].join("\\"))
    }

    fn guide(step: FirstRunStep, size: Vec2, zoom: f32) -> Harness<'static, CraftApp> {
        let reason = synthetic_reason();
        let detected = |name: &str| Detected {
            suggestion: BackendConfig {
                name: name.to_owned(),
                kind: BackendKind::AgentCli,
                model: "claude-code".to_owned(),
                base_url: None,
                ssh_host: None,
                enabled: true,
            },
            reason: reason.clone(),
            needs_key: false,
        };
        let mut app = crate::demo::app(crate::demo::engine(Mode::Beginner, true));
        app.state.first_run = step;
        app.state.detect_tab = Some(crate::detect_tabs::DetectTab::Harnesses);
        let selected = detected("Fixture harness B");
        app.backends = vec![selected.suggestion.clone()];
        app.state.backend = Some(selected.suggestion.name.clone());
        app.detected = Some(vec![detected("Fixture harness A"), selected]);
        let mut initialized = false;
        Harness::builder().with_size(size).with_pixels_per_point(zoom).build_ui_state(
            move |ui, app| {
                if initialized {
                    show(app, ui);
                } else {
                    CraftApp::setup_context(ui.ctx());
                    ui.ctx().request_repaint();
                    initialized = true;
                }
            },
            app,
        )
    }

    #[test]
    fn short_guide_keeps_keyboard_navigation_above_the_window_edge() {
        let height = 250.0;
        let mut h = guide(FirstRunStep::Brain, egui::vec2(720.0, height), 1.0);
        h.state_mut().state.detect_tab = Some(crate::detect_tabs::DetectTab::Custom);
        h.run_steps(3);
        let back = h.get_by_label("Back").rect();
        let next = h.get_by_label("Continue").rect();
        assert!(next.bottom() <= height && back.bottom() <= height);
        assert!(back.right() < next.left() && (back.center().y - next.center().y).abs() < 1.0);

        // Bring the server field from below the fold into view without touching the fixed nav.
        let key_before = h.get_by_label("API key").rect();
        assert!(key_before.top() > next.bottom(), "the short viewport initially hides the key field");
        h.get_by_label("API key").scroll_to_me();
        h.run_steps(3);
        assert!(h.get_by_label("API key").rect().top() < key_before.top(), "the body really scrolled");
        assert_eq!(h.get_by_label("Back").rect(), back);
        assert_eq!(h.get_by_label("Continue").rect(), next);
        h.get_by_label("Back").focus();
        h.run_steps(1);
        h.key_press(egui::Key::Tab);
        h.run_steps(1);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(matches!(h.state().state.first_run, FirstRunStep::Purpose));
        assert_eq!(h.get_by_label("Continue").rect(), next);
        h.get_by_label("Back").focus();
        h.run_steps(1);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(matches!(h.state().state.first_run, FirstRunStep::Brain));
    }

    #[test]
    fn scaled_guide_stacks_welcome_cards_and_preserves_harness_actions() {
        let mut h = guide(FirstRunStep::Welcome, egui::vec2(520.0, 720.0), 1.5);
        h.run_steps(3);
        let simple = h.get_by_label("I'm new to this").rect();
        let experienced = h.get_by_label("Show me everything").rect();
        assert!(simple.bottom() < experienced.top(), "the scaled window needs the two choices stacked");
        assert!((simple.center().x - experienced.center().x).abs() < 1.0);

        h.state_mut().state.first_run = FirstRunStep::Brain;
        h.run_steps(3);
        let select = h.get_by_label("Use this").rect();
        let selected = h.get_by_label("Selected").rect();
        let mut reasons = h.get_all_by_label(&synthetic_reason()).map(|node| node.rect()).collect::<Vec<_>>();
        reasons.sort_by(|a, b| a.top().total_cmp(&b.top()));
        assert_eq!(reasons.len(), 2, "both cards expose the full reason to assistive technology");
        assert!(reasons[0].right() < select.left(), "the path must end before Use this");
        assert!(reasons[1].right() < selected.left(), "the path must end before Selected");
        assert!((select.right() - selected.right()).abs() < 1.0, "both actions stay anchored at the right edge of their card");

        h.state_mut().state.detect_tab = Some(crate::detect_tabs::DetectTab::Custom);
        h.run_steps(3);
        // AccessKit reports the full bounds even when a control is clipped below the fold.
        h.get_by_label("API key").scroll_to_me();
        h.run_steps(3);
        let server = h.get_by_label("Server address").rect();
        let key = h.get_by_label("API key").rect();
        let footer = h.get_by_label("Continue").rect();
        assert!(server.right().max(key.right()) <= footer.right(), "the form stays inside the scaled window");
        assert!(key.bottom() < footer.top(), "the form cannot overlap the fixed footer");
    }
}
