#pragma once

#include "mn_adv/engine.hpp"
#include "mn_adv/platform.hpp"

#include <cstdint>
#include <map>
#include <string>
#include <vector>

namespace mn_adv {

enum class AppScreen : uint8_t {
    Title = 0,
    Playing = 1,
};

enum class OverlayScreen : uint8_t {
    None = 0,
    Pause = 1,
    SaveLoad = 2,
    Settings = 3,
    Backlog = 4,
    Gallery = 5,
    Tips = 6,
};

enum class SaveLoadMode : uint8_t {
    Save = 0,
    Load = 1,
    QuickLoad = 2,
};

struct SaveSlotSummary {
    bool occupied = false;
    std::string label;
    std::string preview;
};

struct SettingsState {
    int tab = 0;         // 0=Basic, 1=Text, 2=Audio
    int focus = 0;       // focused row inside tab
    float master_vol = 1.0f;
    float bgm_vol = 0.8f;
    float sfx_vol = 0.9f;
    float text_speed = 45.0f;
    float auto_delay = 2.0f;
    bool skip_all = false;
};

struct UiState {
    AppScreen screen = AppScreen::Title;
    OverlayScreen overlay = OverlayScreen::None;
    int title_focus = 0;      // 0=NewGame, 1=Continue, 2=Gallery, 3=Settings, 4=Exit
    int choice_focus = 0;
    int pause_focus = 0;      // 0=Save, 1=Load, 2=Tips, 3=Log, 4=Settings, 5=Title
    int hover_toolbar = -1;   // 0..9 for AA1..AA10
    bool has_any_save = false;

    // Save/Load 3x3 (99 manual slots = 11 pages; 18 quick slots = 2 pages)
    SaveLoadMode save_mode = SaveLoadMode::Save;
    int save_page = 0;
    int save_focus = 0;       // 0..8
    std::vector<SaveSlotSummary> page_slots; // 9 entries populated by host

    // Settings
    SettingsState settings;

    // Backlog
    int backlog_scroll = 0;

    // Gallery (0=CG, 1=BGM)
    int gallery_tab = 0;
    int gallery_focus = 0;
    int gallery_page = 0;
    int cg_fullscreen_idx = -1;
    std::string playing_gallery_bgm;

    // Tips
    int tips_focus = 0;
    int tips_scroll = 0;

    // Toast notification (top-left, matches ToastUI.prefab)
    std::string toast_text;
    float toast_timer = 0.0f;

    void show_toast(const std::string& msg, float seconds = 3.5f) {
        toast_text = msg;
        toast_timer = seconds;
    }
    void tick_toast(float dt) {
        if (toast_timer > 0.0f) {
            toast_timer -= dt;
            if (toast_timer <= 0.0f) {
                toast_timer = 0.0f;
                toast_text.clear();
            }
        }
    }
};

struct AtlasGlyph {
    uint32_t x = 0;
    uint32_t y = 0;
    uint32_t w = 0;
    uint32_t h = 0;
    int32_t bearing_x = 0;
    int32_t bearing_y = 0;
    int32_t advance = 0;
};

struct ShapedGlyphStep {
    std::string key;
    int32_t dx = 0;
    int32_t dy = 0;
    int32_t advance = 0;
};

struct FontAtlas {
    std::string file;
    uint32_t width = 0;
    uint32_t height = 0;
    uint32_t font_px = 32;
    std::map<std::string, AtlasGlyph> glyphs;
    std::map<std::string, std::vector<ShapedGlyphStep>> mongolian_runs;

    bool load_from_bundle_json(const JsonValue& bundle_root);
};

enum class TextureKind : uint8_t {
    SolidWhite = 0,
    Background = 1,
    Character = 2,
    FontAtlasR8 = 3,
    UiTexture = 4,
};

struct DrawQuad {
    TextureKind kind = TextureKind::SolidWhite;
    std::string asset_key;
    float u0 = 0.0f;
    float v0 = 0.0f;
    float u1 = 1.0f;
    float v1 = 1.0f;
    Rect dst{};
    uint32_t rgba = 0xFFFFFFFFu;
    bool flip_x = false;
    bool preserve_aspect_bottom_center = false;
};

struct DrawList {
    std::vector<DrawQuad> quads;

    void clear() { quads.clear(); }
    void push_solid(const Rect& dst, uint32_t rgba);
    void push_texture(TextureKind kind, const std::string& asset_key, const Rect& dst,
                      uint32_t rgba = 0xFFFFFFFFu, bool flip_x = false,
                      bool preserve_aspect_bottom_center = false);

    void push_text(const FontAtlas& atlas,
                   const std::string& utf8_text,
                   float origin_x,
                   float origin_y,
                   float max_extent,
                   bool vertical_mongolian,
                   uint32_t rgba = 0xFFFFFFFFu,
                   float scale = 1.0f);

    void push_text_shadowed(const FontAtlas& atlas,
                            const std::string& utf8_text,
                            float origin_x,
                            float origin_y,
                            float max_extent,
                            bool vertical_mongolian,
                            uint32_t rgba,
                            float scale,
                            float shadow_dx,
                            float shadow_dy,
                            uint32_t shadow_rgba = 0x000000C8u);
};

void build_title_draw_list(const FontAtlas& atlas,
                           const std::string& locale,
                           const UiState& ui,
                           float screen_w,
                           float screen_h,
                           DrawList& out);

int hit_test_title_button(const std::string& locale, float screen_w, float screen_h, float mx, float my);
int hit_test_toolbar_button(float screen_w, float screen_h, float mx, float my);
int hit_test_save_slot(float screen_w, float screen_h, float mx, float my);
int hit_test_tips_row(float screen_w, float screen_h, float mx, float my);
bool hit_test_overlay_return(OverlayScreen overlay, float screen_w, float screen_h, float mx, float my);

void build_scene_draw_list(const ConsoleBundle& bundle,
                           const FontAtlas& atlas,
                           const Session& session,
                           float screen_w,
                           float screen_h,
                           float safe_ratio,
                           DrawList& out,
                           const UiState* ui = nullptr);

void build_overlay_draw_list(const ConsoleBundle& bundle,
                             const FontAtlas& atlas,
                             const Session& session,
                             const UiState& ui,
                             float screen_w,
                             float screen_h,
                             float safe_ratio,
                             DrawList& out);

} // namespace mn_adv
