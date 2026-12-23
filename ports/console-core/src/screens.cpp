#include "mn_adv/renderer.hpp"

#include <algorithm>
#include <cstdio>
#include <string>
#include <vector>

namespace mn_adv {

namespace {

// Exact colors from crates/game/src/ui.rs
constexpr uint32_t kInkBlue = 0x26559BFFu;      // Color::srgb(0.149, 0.333, 0.608)
constexpr uint32_t kBadgeBlue = 0x295180FFu;    // Color::srgb_u8(41, 81, 128)
constexpr uint32_t kPaperWhite = 0xFAF9F3FFu;   // Color::srgb_u8(250, 249, 243)
constexpr uint32_t kInkDark = 0x281E16FFu;
constexpr uint32_t kBacklogBg = 0x231F20FFu;    // Color::srgb(35/255, 31/255, 32/255)
constexpr uint32_t kGoldFocus = 0xE6BD68FFu;
constexpr uint32_t kWhite = 0xFFFFFFFFu;

const char* return_btn_asset(const std::string& locale) {
    return (locale == "ja") ? "assets/ui/JPA5.png" : "assets/ui/A5.png";
}

void push_border(DrawList& out, const Rect& r, float t, uint32_t rgba) {
    out.push_solid(Rect{r.x, r.y, r.width, t}, rgba);
    out.push_solid(Rect{r.x, r.y + r.height - t, r.width, t}, rgba);
    out.push_solid(Rect{r.x, r.y, t, r.height}, rgba);
    out.push_solid(Rect{r.x + r.width - t, r.y, t, r.height}, rgba);
}

void draw_pause_overlay(const FontAtlas& atlas, const UiState& ui, float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
    out.push_texture(TextureKind::UiTexture, "assets/ui/A18.png", Rect{0, 0, screen_w, screen_h}, 0xFFFFFFD8u);
    out.push_solid(Rect{0, 0, screen_w, screen_h}, 0x0A0C1299u);

    const float pw = 360.0f * sx;
    const float ph = 500.0f * sy;
    const float px = (screen_w - pw) * 0.5f;
    const float py = (screen_h - ph) * 0.5f;
    out.push_solid(Rect{px, py, pw, ph}, 0x16141CE8u);
    push_border(out, Rect{px, py, pw, ph}, 2.0f * sy, kGoldFocus);

    static constexpr const char* kItems[6] = {
        "保存 (SAVE)",
        "读取 (LOAD)",
        "词条 (TIPS)",
        "记录 (LOG)",
        "设置 (SETTINGS)",
        "返回标题 (TITLE)",
    };
    for (int i = 0; i < 6; ++i) {
        const Rect r{px + 28.0f * sx, py + (28.0f + 74.0f * static_cast<float>(i)) * sy, pw - 56.0f * sx, 60.0f * sy};
        const bool focused = (ui.pause_focus == i);
        out.push_solid(r, focused ? kGoldFocus : 0x2B2836D8u);
        out.push_text(atlas, kItems[i], r.x + 26.0f * sx, r.y + 14.0f * sy, r.width - 52.0f * sx, false,
                      focused ? kInkDark : kWhite, (26.0f / atlas_px) * sy);
    }
}

// Exact port of spawn_slots (crates/game/src/ui.rs lines 10077-10345, 1920x1080 reference)
void draw_saveload_overlay(const FontAtlas& atlas, const Session& session, const UiState& ui,
                           float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
    const bool ja = (session.locale == "ja");
    out.push_texture(TextureKind::UiTexture, "assets/ui/A18.png", Rect{0, 0, screen_w, screen_h});

    // Top navigation: SAVELOAD_NAVIGATION_TOP=18, SAVELOAD_NAVIGATION_HEIGHT=96, column_gap=17.73
    const float tab_w = 280.0f * sx;
    const float tab_h = 96.0f * sy;
    const float tab_y = 18.0f * sy;
    if (ui.save_mode == SaveLoadMode::Save) {
        out.push_texture(TextureKind::UiTexture, ja ? "assets/ui/JPA25.png" : "assets/ui/A25.png",
                         Rect{(screen_w - tab_w) * 0.5f, tab_y, tab_w, tab_h});
    } else {
        const float gap = 17.73f * sx;
        const float total_w = tab_w * 2.0f + gap;
        const float x0 = (screen_w - total_w) * 0.5f;
        out.push_texture(TextureKind::UiTexture, ja ? "assets/ui/JPA26.png" : "assets/ui/A26.png",
                         Rect{x0, tab_y, tab_w, tab_h},
                         ui.save_mode == SaveLoadMode::QuickLoad ? kWhite : 0xFFFFFF99u);
        out.push_texture(TextureKind::UiTexture, ja ? "assets/ui/JPA27.png" : "assets/ui/A27.png",
                         Rect{x0 + tab_w + gap, tab_y, tab_w, tab_h},
                         ui.save_mode == SaveLoadMode::Load ? kWhite : 0xFFFFFF99u);
    }

    // Exact 3x3 grid: left=419, top=123, slot=280x236, column_gap=121, row_gap=7
    const float start_x = 419.0f * sx;
    const float start_y = 123.0f * sy;
    const float slot_w = 280.0f * sx;
    const float slot_h = 236.0f * sy;
    const float gap_x = 121.0f * sx;
    const float gap_y = 7.0f * sy;

    for (int i = 0; i < 9; ++i) {
        const int col = i % 3;
        const int row = i / 3;
        const Rect r{
            start_x + static_cast<float>(col) * (slot_w + gap_x),
            start_y + static_cast<float>(row) * (slot_h + gap_y),
            slot_w,
            slot_h,
        };
        const bool occupied = (static_cast<size_t>(i) < ui.page_slots.size() && ui.page_slots[i].occupied);
        out.push_texture(TextureKind::UiTexture,
                         occupied ? "assets/ui/A16.png" : "assets/ui/A16.png",
                         r);
        if (ui.save_focus == i) {
            push_border(out, r, 4.0f * sy, kGoldFocus);
        }

        const int slot_num = ui.save_page * 9 + i + 1;
        char header[32];
        std::snprintf(header, sizeof(header), "%s %02d",
                      ui.save_mode == SaveLoadMode::QuickLoad ? "Q." : "No.", slot_num);
        out.push_text_shadowed(atlas, header, r.x + 18.0f * sx, r.y + 14.0f * sy, r.width - 36.0f * sx, false,
                               kInkBlue, (22.0f / atlas_px) * sy, 1.0f * sx, 1.0f * sy);
        if (occupied) {
            const auto& s = ui.page_slots[i];
            if (!s.label.empty()) {
                out.push_text(atlas, s.label, r.x + 18.0f * sx, r.y + 52.0f * sy, r.width - 36.0f * sx, false,
                              kInkDark, (19.0f / atlas_px) * sy);
            }
            if (!s.preview.empty()) {
                out.push_text(atlas, s.preview, r.x + 18.0f * sx, r.y + 88.0f * sy, r.width - 36.0f * sx, false,
                              kInkBlue, (20.0f / atlas_px) * sy);
            }
        }
    }

    // Pagination arrows A14/A15 (50x50) + Return button A5 (279x96)
    const int max_pages = (ui.save_mode == SaveLoadMode::QuickLoad) ? 2 : 11;
    out.push_texture(TextureKind::UiTexture, "assets/ui/A14.png", Rect{419.0f * sx, 878.0f * sy, 50.0f * sx, 50.0f * sy});
    out.push_texture(TextureKind::UiTexture, "assets/ui/A15.png", Rect{1451.0f * sx, 878.0f * sy, 50.0f * sx, 50.0f * sy});
    char page_buf[48];
    std::snprintf(page_buf, sizeof(page_buf), "%d / %d", ui.save_page + 1, max_pages);
    out.push_text_shadowed(atlas, page_buf, 920.0f * sx, 886.0f * sy, 140.0f * sx, false,
                           kInkBlue, (26.0f / atlas_px) * sy, 1.0f * sx, 1.0f * sy);
    out.push_texture(TextureKind::UiTexture, return_btn_asset(session.locale),
                     Rect{820.5f * sx, 944.0f * sy, 279.0f * sx, 96.0f * sy});
}

// Exact port of spawn_title_settings (A29 / A29-1 / A29-2 with clean transparent controls + A5 return)
void draw_settings_overlay(const ConsoleBundle& bundle, const FontAtlas& atlas, const Session& session, const UiState& ui,
                           float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
    const bool ja = (session.locale == "ja");
    const char* bg = "assets/ui/A29.png";
    if (ui.settings.tab == 0) bg = ja ? "assets/ui/JPA29.png" : "assets/ui/A29.png";
    else if (ui.settings.tab == 1) bg = ja ? "assets/ui/JPA29-1.png" : "assets/ui/A29-1.png";
    else bg = ja ? "assets/ui/JPA29-2.png" : "assets/ui/A29-2.png";
    out.push_texture(TextureKind::UiTexture, bg, Rect{0, 0, screen_w, screen_h});

    auto draw_control_row = [&](int row, const std::string& label, const std::string& value, float slider_pct) {
        const float y = (270.0f + 118.0f * static_cast<float>(row)) * sy;
        const Rect row_rect{420.0f * sx, y, 1080.0f * sx, 76.0f * sy};
        const bool focused = (ui.settings.focus == row);
        if (focused) {
            out.push_solid(row_rect, 0xE6BD6838u);
            push_border(out, row_rect, 3.0f * sy, kGoldFocus);
        }
        out.push_text(atlas, label, row_rect.x + 24.0f * sx, y + 20.0f * sy, 360.0f * sx, false, kInkBlue, (28.0f / atlas_px) * sy);
        if (slider_pct >= 0.0f) {
            const Rect track{row_rect.x + 410.0f * sx, y + 32.0f * sy, 460.0f * sx, 12.0f * sy};
            out.push_solid(track, 0xB8C4D4FFu);
            out.push_solid(Rect{track.x, track.y, track.width * std::clamp(slider_pct, 0.0f, 1.0f), track.height}, kBadgeBlue);
            const float knob_x = track.x + track.width * std::clamp(slider_pct, 0.0f, 1.0f) - 14.0f * sx;
            out.push_texture(TextureKind::UiTexture, "assets/ui/A8.png", Rect{knob_x, y + 24.0f * sy, 28.0f * sx, 28.0f * sy});
        }
        out.push_text(atlas, value, row_rect.x + 900.0f * sx, y + 20.0f * sy, 170.0f * sx, false, kInkBlue, (26.0f / atlas_px) * sy);
    };

    if (ui.settings.tab == 0) {
        std::string loc_label = session.locale;
        for (const auto& l : bundle.locales) {
            if (l.code == session.locale) { loc_label = l.label; break; }
        }
        draw_control_row(0, "语言 (Language)", loc_label, -1.0f);
        draw_control_row(1, "安全区 (SafeZone)", "90%", 0.90f);
    } else if (ui.settings.tab == 1) {
        char spd[32], ad[32];
        std::snprintf(spd, sizeof(spd), "%.0f /s", ui.settings.text_speed);
        std::snprintf(ad, sizeof(ad), "%.1f s", ui.settings.auto_delay);
        draw_control_row(0, "文字速度", spd, (ui.settings.text_speed - 15.0f) / 85.0f);
        draw_control_row(1, "自动播放延迟", ad, (ui.settings.auto_delay - 0.5f) / 4.5f);
        draw_control_row(2, "跳过模式", ui.settings.skip_all ? "全部文本" : "仅已读", -1.0f);
    } else {
        char mv[32], bv[32], sv[32];
        std::snprintf(mv, sizeof(mv), "%d%%", static_cast<int>(ui.settings.master_vol * 100.0f + 0.5f));
        std::snprintf(bv, sizeof(bv), "%d%%", static_cast<int>(ui.settings.bgm_vol * 100.0f + 0.5f));
        std::snprintf(sv, sizeof(sv), "%d%%", static_cast<int>(ui.settings.sfx_vol * 100.0f + 0.5f));
        draw_control_row(0, "主音量", mv, ui.settings.master_vol);
        draw_control_row(1, "音乐音量", bv, ui.settings.bgm_vol);
        draw_control_row(2, "音效音量", sv, ui.settings.sfx_vol);
    }

    // Exact return button (left=856, bottom=40.1, 279x96)
    out.push_texture(TextureKind::UiTexture, return_btn_asset(session.locale),
                     Rect{856.0f * sx, (1080.0f - 40.1f - 96.0f) * sy, 279.0f * sx, 96.0f * sy});
}

// Exact port of spawn_backlog (BackgroundColor #231F20 + 100-item history + A5 return)
void draw_backlog_overlay(const ConsoleBundle& bundle, const FontAtlas& atlas, const Session& session, const UiState& ui,
                          float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
    out.push_solid(Rect{0, 0, screen_w, screen_h}, kBacklogBg);

    const int total = static_cast<int>(session.history.size());
    constexpr int kVisible = 6;
    const int max_scroll = std::max(0, total - kVisible);
    const int scroll = std::clamp(ui.backlog_scroll, 0, max_scroll);
    const int start_idx = std::max(0, total - kVisible - scroll);

    float y = 76.0f * sy;
    for (int i = start_idx; i < total && (i - start_idx) < kVisible; ++i) {
        const auto& h = session.history[static_cast<size_t>(i)];
        const Rect card{140.0f * sx, y, 1640.0f * sx, 130.0f * sy};
        out.push_solid(card, 0x2E2A2BFFu);
        if (h.speaker && !h.speaker->empty()) {
            const std::string sp = bundle.resolve_speaker_name(session.locale, *h.speaker);
            out.push_text(atlas, sp, card.x + 28.0f * sx, card.y + 14.0f * sy, 420.0f * sx, false, kGoldFocus, (26.0f / atlas_px) * sy);
        }
        out.push_text(atlas, h.text, card.x + 28.0f * sx, card.y + 54.0f * sy, card.width - 56.0f * sx, false, kPaperWhite, (26.0f / atlas_px) * sy);
        y += 142.0f * sy;
    }

    out.push_texture(TextureKind::UiTexture, return_btn_asset(session.locale),
                     Rect{1581.5f * sx, (1080.0f - 44.0f - 96.0f) * sy, 279.0f * sx, 96.0f * sy});
}

// Exact port of spawn_cg_gallery + spawn_gallery_tabs + gallery_return_button (ui.rs lines 13488-13815)
void draw_gallery_overlay(const ConsoleBundle& bundle, const FontAtlas& atlas, const Session& session, const UiState& ui,
                          float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
    const bool ja = (session.locale == "ja");

    std::vector<std::string> cg_keys;
    for (const auto& [k, v] : bundle.backgrounds) {
        if (v.find("/CG/") != std::string::npos || v.find("\\CG\\") != std::string::npos || k.rfind("CG", 0) == 0) {
            cg_keys.push_back(k);
        }
    }
    if (cg_keys.empty()) {
        for (const auto& [k, _] : bundle.backgrounds) {
            cg_keys.push_back(k);
            if (cg_keys.size() >= 18) break;
        }
    }

    if (ui.gallery_tab == 0 && ui.cg_fullscreen_idx >= 0 && static_cast<size_t>(ui.cg_fullscreen_idx) < cg_keys.size()) {
        out.push_texture(TextureKind::Background, cg_keys[static_cast<size_t>(ui.cg_fullscreen_idx)], Rect{0, 0, screen_w, screen_h});
        return;
    }

    out.push_solid(Rect{0, 0, screen_w, screen_h}, kPaperWhite);
    out.push_texture(TextureKind::UiTexture, "assets/ui/A35.png", Rect{0, 0, screen_w, screen_h});

    // Exact spawn_gallery_tabs: left=27.4% (526.08), top=40, each 414x96, column_gap=36
    const float tab_x = screen_w * 0.274f;
    const float tab_y = 40.0f * sy;
    const float tab_w = 414.0f * sx;
    const float tab_h = 96.0f * sy;
    const float tab_gap = 36.0f * sx;
    out.push_texture(TextureKind::UiTexture, ja ? "assets/ui/JPA32.png" : "assets/ui/A32.png",
                     Rect{tab_x, tab_y, tab_w, tab_h}, ui.gallery_tab == 0 ? kWhite : 0xFFFFFF99u);
    out.push_texture(TextureKind::UiTexture, ja ? "assets/ui/JPA33.png" : "assets/ui/A33.png",
                     Rect{tab_x + tab_w + tab_gap, tab_y, tab_w, tab_h}, ui.gallery_tab == 1 ? kWhite : 0xFFFFFF99u);

    if (ui.gallery_tab == 0) {
        // Exact CgGalleryViewport: left=175.3, top=151 (141+10), 3 cols of 504x285, col_gap=30, row_gap=15
        const int base = ui.gallery_page * 6;
        for (int i = 0; i < 6; ++i) {
            const size_t idx = static_cast<size_t>(base + i);
            if (idx >= cg_keys.size()) break;
            const int col = i % 3;
            const int row = i / 3;
            const Rect r{
                (175.3f + static_cast<float>(col) * (505.0f + 30.0f)) * sx,
                (151.0f + static_cast<float>(row) * (285.0f + 15.0f)) * sy,
                504.0f * sx,
                285.0f * sy,
            };
            out.push_texture(TextureKind::Background, cg_keys[idx], r);
            push_border(out, r, 4.0f * sy, ui.gallery_focus == i ? kGoldFocus : kInkBlue);
        }
    } else {
        float y = 166.0f * sy;
        int idx = 0;
        for (const auto& [track_id, _] : bundle.audio) {
            if (idx >= 9) break;
            const Rect r{240.0f * sx, y, 1440.0f * sx, 72.0f * sy};
            const bool focused = (ui.gallery_focus == idx);
            const bool playing = (ui.playing_gallery_bgm == track_id);
            out.push_solid(r, focused ? kGoldFocus : 0x1A1E2CD8u);
            std::string title = track_id;
            auto loc_it = bundle.bgm_names.find(session.locale);
            if (loc_it != bundle.bgm_names.end()) {
                auto nm = loc_it->second.find(track_id);
                if (nm != loc_it->second.end()) title = nm->second;
            }
            if (playing) title = "▶ " + title;
            out.push_text(atlas, title, r.x + 32.0f * sx, r.y + 18.0f * sy, r.width - 64.0f * sx, false,
                          focused ? kInkDark : kWhite, (28.0f / atlas_px) * sy);
            y += 82.0f * sy;
            ++idx;
        }
    }

    // Exact gallery_return_button: left=856, bottom=40.1, 279x96
    out.push_texture(TextureKind::UiTexture, return_btn_asset(session.locale),
                     Rect{856.0f * sx, (1080.0f - 40.1f - 96.0f) * sy, 279.0f * sx, 96.0f * sy});
}

// Exact 1:1 port of spawn_tips_gallery + spawn_standard_tip_content (ui.rs lines 13119-13460)
void draw_tips_overlay(const ConsoleBundle& bundle, const FontAtlas& atlas, const Session& session, const UiState& ui,
                       float screen_w, float screen_h, float sx, float sy, DrawList& out) {
    const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);

    // 1. Fullscreen A42.png artwork (never cover the right watermark/divider with an opaque box!)
    out.push_texture(TextureKind::UiTexture, "assets/ui/A42.png", Rect{0, 0, screen_w, screen_h});

    auto it = bundle.tips.find(session.locale);
    if (it == bundle.tips.end()) it = bundle.tips.find("zh-Hans");
    if (it == bundle.tips.end() || it->second.empty()) return;

    const auto& tips = it->second;
    const int count = static_cast<int>(tips.size());
    const int sel = std::clamp(ui.tips_focus, 0, count - 1);

    // 2. Exact ListScrollView: x=82, top=50, width=400, height=864.05, horizontal padding=10 -> items at x=92, w=380, h=101.3
    constexpr int kRows = 8;
    const int start = std::clamp(sel - kRows / 2, 0, std::max(0, count - kRows));
    for (int i = 0; i < kRows && (start + i) < count; ++i) {
        const int idx = start + i;
        const Rect r{
            92.0f * sx,
            (50.0f + static_cast<float>(i) * 101.3f) * sy,
            380.0f * sx,
            101.3f * sy,
        };
        const bool selected = (idx == sel);
        out.push_texture(TextureKind::UiTexture, "assets/ui/A43.png", r, selected ? 0xFFF2D0FFu : kWhite);
        if (selected) push_border(out, r, 3.0f * sy, kGoldFocus);

        char label_buf[256];
        std::snprintf(label_buf, sizeof(label_buf), "%d. %s", idx + 1, tips[static_cast<size_t>(idx)].title.c_str());
        // Exact left padding=38, right padding=50 inside A43.png so text never touches the blue ornament!
        out.push_text(atlas, label_buf, r.x + 38.0f * sx, r.y + 34.0f * sy, r.width - 88.0f * sx,
                      false, kInkBlue, (24.0f / atlas_px) * sy);
    }

    // 3. Exact A7/A8 scrollbar: track left=472, top=50, w=22, h=864.05; thumb left=465, 36x36
    out.push_texture(TextureKind::UiTexture, "assets/ui/A7.png", Rect{472.0f * sx, 50.0f * sy, 22.0f * sx, 864.05f * sy});
    const float thumb_ratio = (count > 1) ? (static_cast<float>(sel) / static_cast<float>(count - 1)) : 0.0f;
    const float thumb_y = (50.0f + thumb_ratio * (864.05f - 36.0f)) * sy;
    out.push_texture(TextureKind::UiTexture, "assets/ui/A8.png", Rect{465.0f * sx, thumb_y, 36.0f * sx, 36.0f * sy});

    // 4. Exact spawn_standard_tip_content directly over A42.png's paper & watermark:
    //    - Number "No. XX" at x=648, top=96, w=154, h=53, fg=#295180
    //    - Category badge at x=1628, top=96, w=166, h=53, bg=#295180, fg=#FAF9F3
    //    - Title centered around x=1215, top=86, fg=BLUE
    //    - Body at x=624, top=230, w=1170, font_size=31
    const auto& cur = tips[static_cast<size_t>(sel)];
    char num_buf[32];
    std::snprintf(num_buf, sizeof(num_buf), "No. %02d", sel + 1);
    out.push_text(atlas, num_buf, 660.0f * sx, 108.0f * sy, 154.0f * sx, false, kBadgeBlue, (31.0f / atlas_px) * sy);

    if (!cur.category.empty()) {
        out.push_solid(Rect{1628.0f * sx, 96.0f * sy, 166.0f * sx, 53.0f * sy}, kBadgeBlue);
        out.push_text(atlas, cur.category, 1656.0f * sx, 108.0f * sy, 136.0f * sx, false, kPaperWhite, (28.0f / atlas_px) * sy);
    }

    out.push_text(atlas, cur.title, 960.0f * sx, 96.0f * sy, 600.0f * sx, false, kInkBlue, (44.0f / atlas_px) * sy);
    out.push_text(atlas, cur.body, 624.0f * sx, 230.0f * sy, 1170.0f * sx, false, kInkDark, (31.0f / atlas_px) * sy);

    // 5. Exact ReturnButton: left=1581.5, bottom=44, 279x96
    out.push_texture(TextureKind::UiTexture, return_btn_asset(session.locale),
                     Rect{1581.5f * sx, (1080.0f - 44.0f - 96.0f) * sy, 279.0f * sx, 96.0f * sy});
}

} // namespace

int hit_test_toolbar_button(float screen_w, float screen_h, float mx, float my) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    const float panel_w = 1801.0f * sx;
    const float side_margin = (screen_w - panel_w) * 0.5f;
    const float bar_w = 1058.0f * sx;
    const float bar_h = 47.0f * sy;
    const float bar_y = screen_h - 326.5f * sy - bar_h;
    if (my < bar_y || my > bar_y + bar_h) return -1;

    static constexpr float kWidths[10] = {108, 106, 105, 106, 106, 105, 106, 105, 105, 106};
    float x = screen_w - side_margin - bar_w;
    for (int i = 0; i < 10; ++i) {
        const float w = kWidths[i] * sx;
        if (mx >= x && mx <= x + w) return i;
        x += w;
    }
    return -1;
}

int hit_test_save_slot(float screen_w, float screen_h, float mx, float my) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    const float start_x = 419.0f * sx;
    const float start_y = 123.0f * sy;
    const float slot_w = 280.0f * sx;
    const float slot_h = 236.0f * sy;
    const float gap_x = 121.0f * sx;
    const float gap_y = 7.0f * sy;
    for (int i = 0; i < 9; ++i) {
        const float x = start_x + static_cast<float>(i % 3) * (slot_w + gap_x);
        const float y = start_y + static_cast<float>(i / 3) * (slot_h + gap_y);
        if (mx >= x && mx <= x + slot_w && my >= y && my <= y + slot_h) return i;
    }
    return -1;
}

int hit_test_tips_row(float screen_w, float screen_h, float mx, float my) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    const float x0 = 92.0f * sx;
    const float x1 = (92.0f + 380.0f) * sx;
    if (mx < x0 || mx > x1) return -1;
    const float rel_y = my - 50.0f * sy;
    if (rel_y < 0.0f) return -1;
    int row = static_cast<int>(rel_y / (101.3f * sy));
    return (row >= 0 && row < 8) ? row : -1;
}

bool hit_test_overlay_return(OverlayScreen overlay, float screen_w, float screen_h, float mx, float my) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;
    Rect r{};
    if (overlay == OverlayScreen::Tips || overlay == OverlayScreen::Backlog) {
        r = Rect{1581.5f * sx, (1080.0f - 44.0f - 96.0f) * sy, 279.0f * sx, 96.0f * sy};
    } else if (overlay == OverlayScreen::Settings || overlay == OverlayScreen::Gallery) {
        r = Rect{856.0f * sx, (1080.0f - 40.1f - 96.0f) * sy, 279.0f * sx, 96.0f * sy};
    } else if (overlay == OverlayScreen::SaveLoad) {
        r = Rect{820.5f * sx, 944.0f * sy, 279.0f * sx, 96.0f * sy};
    } else {
        return false;
    }
    return mx >= r.x && mx <= r.x + r.width && my >= r.y && my <= r.y + r.height;
}

void build_overlay_draw_list(const ConsoleBundle& bundle,
                             const FontAtlas& atlas,
                             const Session& session,
                             const UiState& ui,
                             float screen_w,
                             float screen_h,
                             float,
                             DrawList& out) {
    const float sx = screen_w / 1920.0f;
    const float sy = screen_h / 1080.0f;

    switch (ui.overlay) {
        case OverlayScreen::Pause:
            draw_pause_overlay(atlas, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::SaveLoad:
            draw_saveload_overlay(atlas, session, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::Settings:
            draw_settings_overlay(bundle, atlas, session, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::Backlog:
            draw_backlog_overlay(bundle, atlas, session, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::Gallery:
            draw_gallery_overlay(bundle, atlas, session, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::Tips:
            draw_tips_overlay(bundle, atlas, session, ui, screen_w, screen_h, sx, sy, out);
            break;
        case OverlayScreen::None:
        default:
            break;
    }

    if (ui.toast_timer > 0.0f && !ui.toast_text.empty()) {
        const float atlas_px = static_cast<float>(atlas.font_px > 0 ? atlas.font_px : 32);
        const Rect tr{32.0f * sx, 32.0f * sy, 520.0f * sx, 64.0f * sy};
        out.push_solid(tr, 0x1A283CE6u);
        push_border(out, tr, 2.0f * sy, kGoldFocus);
        out.push_text(atlas, ui.toast_text, tr.x + 22.0f * sx, tr.y + 16.0f * sy, tr.width - 44.0f * sx,
                      false, kWhite, (25.0f / atlas_px) * sy);
    }
}

} // namespace mn_adv
