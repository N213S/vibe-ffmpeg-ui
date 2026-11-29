use crate::ffmpeg::report_export::ReportExportFormat;
use crate::i18n::{Language, tr};
use crate::models::media::{
    MediaInfo, QueuedFile, StreamDetail, display_clean_path, format_aspect_ratio, format_bytes,
    format_duration, format_streams_summary, friendly_image_codec_label, is_mkv_statistics_tag,
    stream_type_badge,
};
use crate::models::timestamp::format_metadata_value;
use crate::ui::theme::{
    ACCENT_BLUE, card_frame, palette, standard_button_height, status_pill, uniform_button,
    uniform_button_width,
};
use eframe::egui::{self, CornerRadius, Frame, Label, Margin, RichText, Stroke};

#[derive(Debug, Default)]
pub struct InspectorActions {
    pub reprobe: bool,
    pub export_format: Option<ReportExportFormat>,
}

/// Renders the read-only `ffprobe` container, stream, metadata tag, and raw JSON inspector panel.
pub fn render_inspector_panel(
    ui: &mut egui::Ui,
    lang: Language,
    selected_file: Option<&QueuedFile>,
    raw_json_open: &mut bool,
    export_menu_open: &mut bool,
) -> InspectorActions {
    let mut actions = InspectorActions::default();
    let t = tr(lang);

    egui::ScrollArea::vertical()
        .id_salt("inspector_panel_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let Some(item) = selected_file else {
                inspector_card(ui, |ui| {
                    ui.label(RichText::new(t.inspector_title()).size(15.0).strong());
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(t.inspector_empty_hint())
                                .size(12.5)
                                .color(palette(ui).text_muted),
                        )
                        .wrap(),
                    );
                });
                return;
            };

            let file_name = item
                .input_path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| item.input_path.display().to_string());

            // File Header Card
            inspector_card(ui, |ui| {
                let export_label = format!(
                    "{} {}",
                    t.inspector_export(),
                    if *export_menu_open { "▲" } else { "▾" }
                );
                let btn_w = uniform_button_width(
                    ui,
                    &[
                        t.reprobe_btn(),
                        t.inspector_copy_report(),
                        export_label.as_str(),
                    ],
                    84.0,
                );
                let btn_h = standard_button_height(ui);
                let btn_count: usize = if item.media.is_some() { 3 } else { 1 };
                let spacing_x = ui.spacing().item_spacing.x;
                let buttons_total_w =
                    btn_w * (btn_count as f32) + spacing_x * (btn_count.saturating_sub(1) as f32);
                let title_font = egui::TextStyle::Body.resolve(ui.style());
                let title_w = ui.fonts_mut(|f| {
                    f.layout_no_wrap(t.inspector_title().to_string(), title_font, ACCENT_BLUE)
                        .size()
                        .x
                });
                let fits_inline = title_w + spacing_x * 2.0 + buttons_total_w <= ui.available_width();

                if fits_inline {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t.inspector_title()).strong().color(ACCENT_BLUE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if item.media.is_some() {
                                let export_fill = (*export_menu_open).then_some(ACCENT_BLUE);
                                if uniform_button(ui, &export_label, btn_w, btn_h, export_fill)
                                    .clicked()
                                {
                                    *export_menu_open = !*export_menu_open;
                                }
                            }
                            if let Some(ref media) = item.media
                                && uniform_button(ui, t.inspector_copy_report(), btn_w, btn_h, None)
                                    .clicked()
                            {
                                ui.ctx().copy_text(media.formatted_report(&item.input_path));
                            }
                            if uniform_button(ui, t.reprobe_btn(), btn_w, btn_h, None).clicked() {
                                actions.reprobe = true;
                            }
                        });
                    });
                } else {
                    ui.add(
                        Label::new(RichText::new(t.inspector_title()).strong().color(ACCENT_BLUE))
                            .wrap(),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if uniform_button(ui, t.reprobe_btn(), btn_w, btn_h, None).clicked() {
                            actions.reprobe = true;
                        }
                        if let Some(ref media) = item.media
                            && uniform_button(ui, t.inspector_copy_report(), btn_w, btn_h, None)
                                .clicked()
                        {
                            ui.ctx().copy_text(media.formatted_report(&item.input_path));
                        }
                        if item.media.is_some() {
                            let export_fill = (*export_menu_open).then_some(ACCENT_BLUE);
                            if uniform_button(ui, &export_label, btn_w, btn_h, export_fill)
                                .clicked()
                            {
                                *export_menu_open = !*export_menu_open;
                            }
                        }
                    });
                }
                if *export_menu_open && item.media.is_some() {
                    ui.add_space(6.0);
                    let p = palette(ui);
                    Frame::new()
                        .fill(p.bg_main)
                        .stroke(Stroke::new(1.0, p.border_subtle))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let labels: Vec<&str> = ReportExportFormat::ALL
                                    .iter()
                                    .map(|f| f.short_label())
                                    .collect();
                                let fmt_w = uniform_button_width(ui, &labels, 68.0);
                                let fmt_h = standard_button_height(ui);
                                for fmt in ReportExportFormat::ALL {
                                    if uniform_button(ui, fmt.short_label(), fmt_w, fmt_h, None)
                                        .clicked()
                                    {
                                        actions.export_format = Some(*fmt);
                                        *export_menu_open = false;
                                    }
                                }
                            });
                        });
                }
                ui.add_space(4.0);
                ui.add(Label::new(RichText::new(file_name).size(14.5).strong()).wrap());
                ui.add(
                    Label::new(
                        RichText::new(display_clean_path(&item.input_path))
                            .monospace()
                            .size(11.0)
                            .color(palette(ui).text_muted),
                    )
                    .wrap(),
                );
                if let Some(ref err) = item.probe_error {
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(err)
                                .size(12.0)
                                .color(palette(ui).accent_red),
                        )
                        .wrap(),
                    );
                }
            });

            let Some(ref media) = item.media else {
                ui.add_space(8.0);
                inspector_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new(t.inspecting_streams())
                                .size(12.5)
                                .color(palette(ui).text_muted),
                        );
                    });
                });
                return;
            };

            ui.add_space(8.0);
            render_container_card(ui, lang, media);

            if !media.format_tags.is_empty() {
                ui.add_space(8.0);
                render_metadata_tags_card(ui, lang, media);
            }

            for stream in &media.streams {
                ui.add_space(8.0);
                render_stream_card(ui, lang, stream, media.is_still_image && !media.has_audio);
            }

            ui.add_space(8.0);
            render_raw_json_card(ui, lang, media, raw_json_open);
        });

    actions
}

fn inspector_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    card_frame(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add_contents(ui);
    });
}

fn kv_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(RichText::new(label).size(12.0).color(palette(ui).text_muted));
    ui.add(Label::new(RichText::new(value).size(12.0)).wrap());
    ui.end_row();
}

fn render_container_card(ui: &mut egui::Ui, lang: Language, media: &MediaInfo) {
    let t = tr(lang);
    inspector_card(ui, |ui| {
        ui.label(RichText::new(t.inspector_container_section()).strong());
        ui.add_space(6.0);

        let format_val = match media.format_long_name.as_deref() {
            Some(long) if !long.is_empty() => format!("{} ({long})", media.format_name),
            _ => media.format_name.clone(),
        };
        let size_val = format!(
            "{} ({} B)",
            format_bytes(media.file_size_bytes),
            media.file_size_bytes
        );
        let dur_val = media
            .duration_secs
            .map(|d| format!("{} ({d:.3} s)", format_duration(d)))
            .unwrap_or_else(|| "N/A".to_string());
        let br_val = media
            .bit_rate
            .map(|bps| format!("{} kbps ({bps} bps)", bps / 1000))
            .unwrap_or_else(|| "N/A".to_string());

        let is_pure_still_image = media.is_still_image && !media.has_audio;
        let streams_val = format_streams_summary(media);

        egui::Grid::new("inspector_container_grid")
            .num_columns(2)
            .spacing(egui::vec2(12.0, 4.0))
            .show(ui, |ui| {
                kv_row(ui, t.inspector_format_label(), &format_val);
                kv_row(ui, "Size", &size_val);
                if !is_pure_still_image {
                    kv_row(ui, t.inspector_duration_label(), &dur_val);
                    kv_row(ui, t.inspector_bitrate_label(), &br_val);
                }
                kv_row(ui, t.inspector_streams_section(), &streams_val);
                if !is_pure_still_image
                    && let Some(start) = media.start_time_secs
                {
                    kv_row(ui, "Start Time", &format!("{start:.3} s"));
                }
                if let Some(score) = media.probe_score {
                    let score_txt = if is_pure_still_image {
                        format!("{score}/100 (standard for still image)")
                    } else {
                        format!("{score}/100")
                    };
                    kv_row(ui, "Probe Score", &score_txt);
                }
            });
    });
}

fn render_metadata_tags_card(ui: &mut egui::Ui, lang: Language, media: &MediaInfo) {
    let t = tr(lang);
    inspector_card(ui, |ui| {
        ui.label(RichText::new(t.inspector_metadata_section()).strong());
        ui.add_space(6.0);
        egui::Grid::new("inspector_format_tags_grid")
            .num_columns(2)
            .spacing(egui::vec2(12.0, 4.0))
            .show(ui, |ui| {
                for (k, v) in &media.format_tags {
                    kv_row(ui, k, &format_metadata_value(v));
                }
            });
    });
}

fn render_stream_card(
    ui: &mut egui::Ui,
    lang: Language,
    stream: &StreamDetail,
    is_pure_still_image: bool,
) {
    let t = tr(lang);
    let is_image_stream =
        stream.is_attached_pic || (is_pure_still_image && stream.codec_type == "video");
    inspector_card(ui, |ui| {
        let type_upper = stream_type_badge(stream, is_pure_still_image);
        let p = palette(ui);
        let badge_color = if stream.is_attached_pic {
            p.accent_amber
        } else {
            match stream.codec_type.as_str() {
                "video" => p.accent_blue,
                "audio" => p.accent_green,
                "subtitle" => p.accent_amber,
                _ => p.text_muted,
            }
        };

        ui.horizontal_wrapped(|ui| {
            status_pill(ui, &type_upper, badge_color);
            ui.label(RichText::new(format!("Stream #{}", stream.index)).strong());
            ui.label(
                RichText::new(stream.codec_name.to_ascii_uppercase())
                    .strong()
                    .color(badge_color),
            );
            if stream.is_default {
                status_pill(ui, "Default", ACCENT_BLUE);
            }
            if stream.is_forced {
                status_pill(ui, "Forced", p.accent_amber);
            }
            if let Some(ref code) = stream.language {
                status_pill(ui, code, p.text_muted);
            }
        });

        ui.add_space(6.0);
        egui::Grid::new(("inspector_stream_grid", stream.index))
            .num_columns(2)
            .spacing(egui::vec2(12.0, 4.0))
            .show(ui, |ui| {
                let codec_val = if is_image_stream
                    && let Some(friendly) = friendly_image_codec_label(&stream.codec_name)
                {
                    format!("{} ({friendly})", stream.codec_name)
                } else {
                    match stream.codec_long_name.as_deref() {
                        Some(long) if !long.is_empty() => format!("{} ({long})", stream.codec_name),
                        _ => stream.codec_name.clone(),
                    }
                };
                kv_row(ui, "Codec", &codec_val);

                if let Some(ref profile) = stream.profile {
                    kv_row(ui, "Profile", profile);
                }
                if let Some(ref tag) = stream.codec_tag_string
                    && !tag.is_empty()
                    && tag != "0x0000"
                    && tag != "[0][0][0][0]"
                {
                    kv_row(ui, "Codec Tag", tag);
                }
                if let (Some(w), Some(h)) = (stream.width, stream.height) {
                    kv_row(ui, t.resolution(), &format!("{w}x{h}"));
                    if is_image_stream
                        && let Some(ar) = format_aspect_ratio(w, h)
                    {
                        kv_row(ui, "Aspect Ratio", &ar);
                    }
                }
                if let Some(ref pix) = stream.pixel_format {
                    kv_row(ui, t.pixel_format(), pix);
                }
                let color_parts: Vec<&str> = [
                    stream.color_space.as_deref(),
                    stream.color_range.as_deref(),
                    stream.color_transfer.as_deref(),
                    stream.color_primaries.as_deref(),
                ]
                .into_iter()
                .flatten()
                .filter(|s| !s.is_empty())
                .collect();
                if !color_parts.is_empty() {
                    kv_row(ui, "Color", &color_parts.join(" / "));
                }
                if !is_image_stream
                    && let Some(fps) = stream.fps
                {
                    let avg = stream.avg_frame_rate.as_deref().unwrap_or("-");
                    let r = stream.r_frame_rate.as_deref().unwrap_or("-");
                    kv_row(ui, t.frame_rate(), &format!("{fps:.3} fps (avg: {avg}, r: {r})"));
                }
                if !is_image_stream
                    && let Some(frames) = stream.nb_frames
                {
                    let count_label = if stream.codec_type == "subtitle" {
                        "Elements"
                    } else {
                        "Frames"
                    };
                    kv_row(ui, count_label, &frames.to_string());
                }
                if let Some(sr) = stream.sample_rate {
                    kv_row(ui, t.sample_rate(), &format!("{sr} Hz"));
                }
                if let Some(bd) = stream.bit_depth {
                    kv_row(ui, "Bit Depth", &format!("{bd}-bit"));
                }
                if let Some(ch) = stream.channels {
                    let layout = stream
                        .channel_layout
                        .as_deref()
                        .map(|l| format!(" ({l})"))
                        .unwrap_or_default();
                    kv_row(ui, t.channels(), &format!("{ch} ch{layout}"));
                }
                if let Some(br) = stream.bit_rate {
                    kv_row(ui, t.metric_bitrate(), &format!("{} kbps ({br} bps)", br / 1000));
                }
                if !is_image_stream
                    && let Some(dur) = stream.duration_secs
                {
                    kv_row(ui, t.inspector_duration_label(), &format!("{dur:.3} s"));
                }
                if let Some(ref lang_code) = stream.language {
                    kv_row(ui, "Language", lang_code);
                }
                if let Some(ref title) = stream.title {
                    kv_row(ui, "Title", title);
                }
                for (k, v) in &stream.tags {
                    if k != "language" && k != "title" && !is_mkv_statistics_tag(k) {
                        kv_row(ui, k, &format_metadata_value(v));
                    }
                }
            });
    });
}

fn render_raw_json_card(
    ui: &mut egui::Ui,
    lang: Language,
    media: &MediaInfo,
    raw_json_open: &mut bool,
) {
    let t = tr(lang);
    inspector_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let arrow = if *raw_json_open { "▼" } else { "▶" };
            let toggle_label = format!("{arrow} {}", t.inspector_raw_json());
            let btn_w = uniform_button_width(
                ui,
                &[toggle_label.as_str(), t.inspector_copy_json()],
                100.0,
            );
            let btn_h = standard_button_height(ui);
            if uniform_button(ui, &toggle_label, btn_w, btn_h, None).clicked() {
                *raw_json_open = !*raw_json_open;
            }
            if !media.raw_json.is_empty()
                && uniform_button(ui, t.inspector_copy_json(), btn_w, btn_h, None).clicked()
            {
                ui.ctx().copy_text(media.raw_json.clone());
            }
        });

        if *raw_json_open {
            ui.add_space(6.0);
            let p = palette(ui);
            Frame::new()
                .fill(p.bg_main)
                .stroke(Stroke::new(1.0, p.border_subtle))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt("inspector_raw_json_scroll")
                        .min_scrolled_height(160.0)
                        .max_height(260.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(&media.raw_json)
                                        .monospace()
                                        .size(11.0)
                                        .color(palette(ui).text_muted),
                                )
                                .wrap(),
                            );
                        });
                });
        }
    });
}
