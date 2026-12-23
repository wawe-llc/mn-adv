#include "mn_adv/renderer.hpp"

#include <algorithm>
#include <cctype>
#include <cstdio>

namespace mn_adv {

namespace {

// Exact dialogue ink color from crates/game/src/ui.rs: Color::srgb(0.149, 0.333, 0.608)
constexpr uint32_t kDialogueBlueRgba = 0x26559BFFu;
constexpr uint32_t kTitleLabelInkRgba = 0x38240FFFu;

bool iequals_local(const std::string& a, const std::string& b) {
    if (a.size() != b.size()) return false;
    for (size_t i = 0; i < a.size(); ++i) {
        if (std::tolower(static_cast<unsigned char>(a[i])) !=
            std::tolower(static_cast<unsigned char>(b[i]))) {
            return false;
        }
    }
    return true;
}

// Exact portrait_fit() from crates/game/src/ui.rs
float portrait_fit(const std::string& id) {
    if (iequals_local(id, "zhaba")) return 1.085f;
    if (iequals_local(id, "xiba")) return 0.915f;
    if (iequals_local(id, "wu")) return 0.92f;
    if (iequals_local(id, "biligema")) return 1.14f;
    return 1.0f;
}

uint32_t next_utf8_codepoint(const std::string& s, size_t& i) {
    unsigned char c = static_cast<unsigned char>(s[i++]);
    if ((c & 0x80u) == 0) return c;
    if ((c & 0xE0u) == 0xC0u && i < s.size()) {
        uint32_t cp = (c & 0x1Fu) << 6;
        cp |= static_cast<unsigned char>(s[i++]) & 0x3Fu;
        return cp;
    }
    if ((c & 0xF0u) == 0xE0u && i + 1 < s.size()) {
        uint32_t cp = (c & 0x0Fu) << 12;
        cp |= (static_cast<unsigned char>(s[i++]) & 0x3Fu) << 6;
        cp |= static_cast<unsigned char>(s[i++]) & 0x3Fu;
        return cp;
    }
    if ((c & 0xF8u) == 0xF0u && i + 2 < s.size()) {
        uint32_t cp = (c & 0x07u) << 18;
        cp |= (static_cast<unsigned char>(s[i++]) & 0x3Fu) << 12;
        cp |= (static_cast<unsigned char>(s[i++]) & 0x3Fu) << 6;
        cp |= static_cast<unsigned char>(s[i++]) & 0x3Fu;
        return cp;
    }
    return '?';
}

Rect psd_title_button_rect(const std::string& locale, int index, float sx, float sy) {
    if (locale == "mn-Mong") {
        return Rect{(57.0f + 140.0f * static_cast<float>(index)) * sx, 476.0f * sy, 120.0f * sx, 546.0f * sy};
    }
    return Rect{69.0f * sx, (523.0f + 98.0f * static_cast<float>(index)) * sy, 522.0f * sx, 88.0f * sy};
}

std::string psd_title_button_path(const std::string& locale, int index, bool hover) {
    const char* suffix = hover ? "-hover.png" : "-normal.png";
    std::string prefix = "generic-r85";
    if (locale == "zh-Hans") prefix = "zh-r85";
    else if (locale == "ja") prefix = "ja-r85";
    else if (locale == "mn-Mong") prefix = "mn-r89";

    if (prefix == "generic-r85") {
        return std::string("assets/ui/title-psd/generic-r85") + suffix;
    }
    return std::string("assets/ui/title-psd/") + prefix + "-" + std::to_string(index) + suffix;
}

const char* generic_title_label(const std::string& locale, int index) {
    if (index < 0 || index >= 5) return nullptr;
    if (locale == "zh-Hant") {
        static constexpr const char* kLabels[5] = {"開始遊戲", "讀取進度", "鑑賞室", "設定", "結束遊戲"};
        return kLabels[index];
    }
    if (locale == "mn-Cyrl") {
        static constexpr const char* kLabels[5] = {"Шинэ тоглоом", "Тоглоом ачаалах", "Цуглуулга", "Тохиргоо", "Гарах"};
        return kLabels[index];
    }
    if (locale == "en") {
        static constexpr const char* kLabels[5] = {"New Game", "Continue", "Gallery", "Settings", "Exit"};
        return kLabels[index];
    }
    if (locale == "ru") {
        static constexpr const char* kLabels[5] = {"Новая игра", "Продолжить", "Галерея", "Настройки", "Выход"};
        return kLabels[index];
    }
    return nullptr;
}

} // namespace

bool FontAtlas::load_from_bundle_json(const JsonValue& bundle_root) {
    const JsonValue* fa = bundle_root.get("font_atlas");
    if (!fa || !fa->is_object()) return false;
    if (const auto* f = fa->get("file")) file = f->as_string();
    if (const auto* w = fa->get("width")) width = static_cast<uint32_t>(w->as_int(0));
    if (const auto* h = fa->get("height")) height = static_cast<uint32_t>(h->as_int(0));
    if (const auto* px = fa->get("font_px")) font_px = static_cast<uint32_t>(px->as_int(32));

    glyphs.clear();
    if (const auto* gs = fa->get("glyphs"); gs && gs->is_object()) {
        for (const auto& [key, val] : gs->as_object()) {
            AtlasGlyph g;
            if (const auto* v = val.get("x")) g.x = static_cast<uint32_t>(v->as_int());
            if (const auto* v = val.get("y")) g.y = static_cast<uint32_t>(v->as_int());
            if (const auto* v = val.get("w")) g.w = static_cast<uint32_t>(v->as_int());
            if (const auto* v = val.get("h")) g.h = static_cast<uint32_t>(v->as_int());
            if (const auto* v = val.get("bearing_x")) g.bearing_x = static_cast<int32_t>(v->as_int());
            if (const auto* v = val.get("bearing_y")) g.bearing_y = static_cast<int32_t>(v->as_int());
            if (const auto* v = val.get("advance")) g.advance = static_cast<int32_t>(v->as_int());
            glyphs.emplace(key, g);
        }
    }

    mongolian_runs.clear();
    if (const auto* mr = fa->get("mongolian_runs"); mr && mr->is_object()) {
        for (const auto& [text, arr] : mr->as_object()) {
            if (!arr.is_array()) continue;
            std::vector<ShapedGlyphStep> steps;
            steps.reserve(arr.as_array().size());
            for (const auto& item : arr.as_array()) {
                ShapedGlyphStep step;
                if (const auto* v = item.get("key")) step.key = v->as_string();
                if (const auto* v = item.get("dx")) step.dx = static_cast<int32_t>(v->as_int());
                if (const auto* v = item.get("dy")) step.dy = static_cast<int32_t>(v->as_int());
                if (const auto* v = item.get("advance")) step.advance = static_cast<int32_t>(v->as_int());
                steps.push_back(std::move(step));
            }
            mongolian_runs.emplace(text, std::move(steps));
        }
    }
    return width > 0 && height > 0;
}

void DrawList::push_solid(const Rect& dst, uint32_t rgba) {
    quads.push_back(DrawQuad{TextureKind::SolidWhite, {}, 0.0f, 0.0f, 1.0f, 1.0f, dst, rgba, false, false});
}

void DrawList::push_texture(TextureKind kind, const std::string& asset_key, const Rect& dst,
                            uint32_t rgba, bool flip_x, bool preserve_aspect_bottom_center) {
    quads.push_back(DrawQuad{kind, asset_key, 0.0f, 0.0f, 1.0f, 1.0f, dst, rgba, flip_x, preserve_aspect_bottom_center});
}

void DrawList::push_text(const FontAtlas& atlas,
                         const std::string& utf8_text,
                         float origin_x,
                         float origin_y,
                         float max_extent,
                         bool vertical_mongolian,
                         uint32_t rgba,
                         float scale) {
    if (atlas.width == 0 || atlas.height == 0 || utf8_text.empty()) return;
    const float inv_w = 1.0f / static_cast<float>(atlas.width);
    const float inv_h = 1.0f / static_cast<float>(atlas.height);
    const float line_step = static_cast<float>(atlas.font_px) * scale * 1.35f;

    if (vertical_mongolian) {
        auto run_it = atlas.mongolian_runs.find(utf8_text);
        if (run_it != atlas.mongolian_runs.end()) {
            float col_x = origin_x;
            float pen_y = origin_y;
            for (const auto& step : run_it->second) {
                const float adv = static_cast<float>(step.advance) * scale;
                if (pen_y - origin_y + adv > max_extent && pen_y > origin_y) {
                    pen_y = origin_y;
                    col_x += line_step;
                }
                auto g_it = atlas.glyphs.find(step.key);
                if (g_it != atlas.glyphs.end() && g_it->second.w > 0 && g_it->second.h > 0) {
                    const AtlasGlyph& g = g_it->second;
                    DrawQuad q;
                    q.kind = TextureKind::FontAtlasR8;
                    q.u0 = static_cast<float>(g.x) * inv_w;
                    q.v0 = static_cast<float>(g.y) * inv_h;
                    q.u1 = static_cast<float>(g.x + g.w) * inv_w;
                    q.v1 = static_cast<float>(g.y + g.h) * inv_h;
                    q.dst = Rect{
                        col_x + static_cast<float>(step.dx + g.bearing_x) * scale,
                        pen_y + static_cast<float>(step.dy + g.bearing_y) * scale,
                        static_cast<float>(g.w) * scale,
                        static_cast<float>(g.h) * scale,
                    };
                    q.rgba = rgba;
                    quads.push_back(std::move(q));
                }
                pen_y += adv;
            }
            return;
        }
    }

    float pen_x = origin_x;
    float pen_y = origin_y + static_cast<float>(atlas.font_px) * scale;
    size_t i = 0;
    while (i < utf8_text.size()) {
        uint32_t cp = next_utf8_codepoint(utf8_text, i);
        if (cp == '\n') {
            pen_x = origin_x;
            pen_y += line_step;
            continue;
        }
        char key_buf[24];
        std::snprintf(key_buf, sizeof(key_buf), "u+%x", cp);
        auto g_it = atlas.glyphs.find(key_buf);
        if (g_it == atlas.glyphs.end()) {
            pen_x += static_cast<float>(atlas.font_px) * scale * 0.5f;
            continue;
        }
        const AtlasGlyph& g = g_it->second;
        const float adv = static_cast<float>(g.advance) * scale;
        if (pen_x - origin_x + adv > max_extent && pen_x > origin_x) {
            pen_x = origin_x;
            pen_y += line_step;
        }
        if (g.w > 0 && g.h > 0) {
            DrawQuad q;
            q.kind = TextureKind::FontAtlasR8;
            q.u0 = static_cast<float>(g.x) * inv_w;
            q.v0 = static_cast<float>(g.y) * inv_h;
            q.u1 = static_cast<float>(g.x + g.w) * inv_w;
            q.v1 = static_cast<float>(g.y + g.h) * inv_h;
            q.dst = Rect{
                pen_x + static_cast<float>(g.bearing_x) * scale,
                pen_y + static_cast<float>(g.bearing_y) * scale,
                static_cast<float>(g.w) * scale,
                static_cast<float>(g.h) * scale,
            };
            q.rgba = rgba;
            quads.push_back(std::move(q));
        }
        pen_x += adv;
    }
}

void DrawList::push_text_shadowed(const FontAtlas& atlas,
                                  const std::string& utf8_text,
                                  float origin_x,
                                  float origin_y,
                                  float max_extent,
                                  bool vertical_mongolian,
                                  uint32_t rgba,
                                  float scale,
                                  float shadow_dx,
                                  float shadow_dy,
                                  uint32_t shadow_rgba) {
    push_text(atlas, utf8_text, origin_x + shadow_dx, origin_y + shadow_dy, max_extent, vertical_mongolian, shadow_rgba, scale);
    push_text(atlas, utf8_text, origin_x, origin_y, max_extent, vertical_mongolian, rgba, scale);
}

void build_title_draw_list(const FontAtlas& atlas,
                           const std::string& locale,
                           const UiState& ui,
                           float screen_w,
                           float screen_h,
                           DrawList& out) {
    out.clear();
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    const bool is_mn = (locale == "mn-Mong");

    // 1. PSD Title Background + Frame (exact spawn_title_content order)
    out.push_texture(TextureKind::UiTexture, "assets/ui/title-psd/academy-op-background.jpg", Rect{0, 0, screen_w, screen_h});
    out.push_texture(TextureKind::UiTexture, "assets/ui/title-psd/frame-r91.png", Rect{0, 0, screen_w, screen_h});

    // 2. Title Logo (exact psd_title_logo_box)
    const Rect logo_rect = is_mn
        ? Rect{112.0f * sx, 101.0f * sy, 555.0f * sx, 373.0f * sy}
        : Rect{61.0f * sx, 42.0f * sy, 555.0f * sx, 373.0f * sy};
    out.push_texture(TextureKind::UiTexture, "assets/ui/title-psd/logo-r92.png", logo_rect);

    // 3. Five PSD Title Buttons (NewGame, Continue, Gallery, Settings, Exit)
    for (int i = 0; i < 5; ++i) {
        const bool enabled = (i != 1) || ui.has_any_save;
        const bool focused = (ui.title_focus == i) && enabled;
        const Rect btn = psd_title_button_rect(locale, i, sx, sy);
        const uint32_t tint = enabled ? 0xFFFFFFFFu : 0xFFFFFF73u;
        out.push_texture(TextureKind::UiTexture, psd_title_button_path(locale, i, focused), btn, tint);

        if (const char* label = generic_title_label(locale, i)) {
            out.push_text(
                atlas,
                label,
                btn.x + 172.0f * sx,
                btn.y + 24.0f * sy,
                342.0f * sx,
                false,
                enabled ? kTitleLabelInkRgba : 0x38240F73u,
                (36.0f / static_cast<float>(atlas.font_px)) * sy);
        }
    }
}

int hit_test_title_button(const std::string& locale, float screen_w, float screen_h, float mx, float my) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    for (int i = 0; i < 5; ++i) {
        const Rect r = psd_title_button_rect(locale, i, sx, sy);
        if (mx >= r.x && mx <= r.x + r.width && my >= r.y && my <= r.y + r.height) {
            return i;
        }
    }
    return -1;
}

void build_scene_draw_list(const ConsoleBundle& bundle,
                           const FontAtlas& atlas,
                           const Session& session,
                           float screen_w,
                           float screen_h,
                           float safe_ratio,
                           DrawList& out,
                           const UiState* ui) {
    out.clear();
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    const bool is_mn_vertical = (session.locale == "mn-Mong");
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);

    // 1. Full-screen background
    if (session.background && !session.background->empty()) {
        out.push_texture(TextureKind::Background, *session.background, Rect{0.0f, 0.0f, screen_w, screen_h});
    } else {
        out.push_solid(Rect{0.0f, 0.0f, screen_w, screen_h}, 0x000000FFu);
    }

    // 2. Characters: exact stage_actor_slot (100% height envelope, floor-anchored bottom=0%) + portrait_fit
    for (const auto& actor : session.actors) {
        if (!actor.visible) continue;
        const bool is_prop = iequals_local(actor.id, "guanggao");
        const float fit = is_prop ? 1.0f : portrait_fit(actor.id);
        const float slot_h_pct = (is_prop ? 80.0f : 100.0f) * actor.scale * fit;
        const float base_bottom_pct = is_prop ? 13.0f : 0.0f;
        const float char_h = (slot_h_pct / 100.0f) * screen_h;
        const float anchor_x = (actor.pos_x / 100.0f) * screen_w;
        const float bottom_y = screen_h - ((base_bottom_pct + actor.pos_y) / 100.0f) * screen_h;
        out.push_texture(
            TextureKind::Character,
            actor.id + "/" + actor.appearance,
            Rect{anchor_x, bottom_y - char_h, char_h, char_h},
            actor.tint_rgba,
            actor.flip_x,
            true);
    }

    // 3. Exact DialoguePanel (spawn_game + spawn_dialogue_contents at 1920x1080)
    if (session.printer_visible && !session.text.empty()) {
        const float panel_w = 1801.0f * sx;
        const float panel_h = 312.0f * sy;
        const float side_margin = (screen_w - panel_w) * 0.5f;
        const float panel_x = side_margin;
        const float panel_y = screen_h - 11.0f * sy - panel_h;

        out.push_texture(
            TextureKind::UiTexture,
            "assets/ui/A1-linear-alpha.png",
            Rect{panel_x, panel_y, panel_w, panel_h});

        // Exact GameControlPanel (AA1..AA10 normal, AB1..AB10 hover, red tint on active Auto/Skip)
        struct CtrlIcon { const char* normal; const char* hover; float w; };
        static constexpr CtrlIcon kControls[10] = {
            {"assets/ui/AA1.png", "assets/ui/AB1.png", 108.0f},
            {"assets/ui/AA2.png", "assets/ui/AB2.png", 106.0f},
            {"assets/ui/AA3.png", "assets/ui/AB3.png", 105.0f},
            {"assets/ui/AA4.png", "assets/ui/AB4.png", 106.0f},
            {"assets/ui/AA8.png", "assets/ui/AB8.png", 106.0f},
            {"assets/ui/AA7.png", "assets/ui/AB7.png", 105.0f},
            {"assets/ui/AA6.png", "assets/ui/AB6.png", 106.0f},
            {"assets/ui/AA5.png", "assets/ui/AB5.png", 105.0f},
            {"assets/ui/AA9.png", "assets/ui/AB9.png", 105.0f},
            {"assets/ui/AA10.png", "assets/ui/AB10.png", 106.0f},
        };
        const float bar_w = 1058.0f * sx;
        const float bar_h = 47.0f * sy;
        const float bar_y = screen_h - 326.5f * sy - bar_h;
        float bar_x = screen_w - side_margin - bar_w;
        for (int i = 0; i < 10; ++i) {
            const float overlap = (i == 0) ? 0.0f : (2.0f * sx);
            const float cw = kControls[i].w * sx;
            const bool hovered = ui && (ui->hover_toolbar == i);
            const bool active_toggle = (i == 2 && session.auto_mode) || (i == 3 && session.skip_mode);
            const uint32_t tint = active_toggle ? 0xFF6060FFu : 0xFFFFFFFFu;
            out.push_texture(TextureKind::UiTexture,
                             (hovered || active_toggle) ? kControls[i].hover : kControls[i].normal,
                             Rect{bar_x - overlap, bar_y, cw + overlap, bar_h}, tint);
            bar_x += cw;
        }

        // Exact SpeakerPanel (left=0, top=-110, w=446, h=110; SpeakerText left=43.2, top=24.1, size=40, Royal Blue + shadow)
        if (session.speaker && !session.speaker->empty()) {
            const std::string display_name = bundle.resolve_speaker_name(session.locale, *session.speaker);
            const float np_w = 446.0f * sx;
            const float np_h = 110.0f * sy;
            const float np_x = panel_x;
            const float np_y = panel_y - np_h;
            out.push_texture(TextureKind::UiTexture, "assets/ui/A2.png", Rect{np_x, np_y, np_w, np_h});
            out.push_text_shadowed(
                atlas,
                display_name,
                np_x + 43.2f * sx,
                np_y + 24.1f * sy,
                357.4f * sx,
                is_mn_vertical,
                kDialogueBlueRgba,
                (40.0f / atlas_px) * sy,
                1.5f * sx,
                1.5f * sy);
        }

        // Exact BodyText (left=108.0, right=74.0/100.0, top=63.6, size=30, Royal Blue + shadow)
        const std::string shown_text = is_mn_vertical ? session.text : session.visible_text();
        const float inset_l = 108.0f * sx;
        const float inset_r = ((session.locale == "en" || session.locale == "ru") ? 100.0f : 74.0f) * sx;
        out.push_text_shadowed(
            atlas,
            shown_text,
            panel_x + inset_l,
            panel_y + 63.6f * sy,
            is_mn_vertical ? (240.0f * sy) : (panel_w - inset_l - inset_r),
            is_mn_vertical,
            kDialogueBlueRgba,
            (30.0f / atlas_px) * sy,
            1.5f * sx,
            1.5f * sy);
    }

    // 4. Exact ChoiceRoot (left=24%, right=24%, top=28%, row_gap=15, A2.png, Royal Blue + shadow)
    if (!session.choices.empty()) {
        const float x = screen_w * 0.24f;
        const float btn_w = screen_w * 0.52f;
        const float btn_h = 84.0f * sy;
        const float gap = 15.0f * sy;
        float y = screen_h * 0.28f;
        for (size_t i = 0; i < session.choices.size(); ++i) {
            const bool focused = ui && (ui->choice_focus == static_cast<int>(i));
            out.push_texture(TextureKind::UiTexture, "assets/ui/A2.png", Rect{x, y, btn_w, btn_h},
                             focused ? 0xFFF2D0FFu : 0xFFFFFFFFu);
            out.push_text_shadowed(
                atlas,
                session.choices[i].summary,
                x + 56.0f * sx,
                y + 20.0f * sy,
                btn_w - 112.0f * sx,
                is_mn_vertical,
                kDialogueBlueRgba,
                (34.0f / atlas_px) * sy,
                1.5f * sx,
                1.5f * sy);
            y += btn_h + gap;
        }
    }

    // 5. Secondary screens & Toast overlay
    if (ui) {
        build_overlay_draw_list(bundle, atlas, session, *ui, screen_w, screen_h, safe_ratio, out);
    }
}

} // namespace mn_adv
