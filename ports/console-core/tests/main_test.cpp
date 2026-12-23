#include "mn_adv/audio_mixer.hpp"
#include "mn_adv/engine.hpp"
#include "mn_adv/renderer.hpp"

#include <cmath>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

#define CHECK(cond)                                                                      \
    do {                                                                                 \
        if (!(cond)) {                                                                   \
            std::cerr << "CHECK FAILED at line " << __LINE__ << ": " << #cond << "\n";   \
            std::exit(1);                                                                \
        }                                                                                \
    } while (0)

namespace {

class MockConsoleHost : public mn_adv::PlatformHost {
public:
    mn_adv::ConsolePlatform platform() const override { return mn_adv::ConsolePlatform::PlayStation; }
    mn_adv::ConfirmButton system_confirm_button() const override { return mn_adv::ConfirmButton::South; }
    std::string system_locale_bcp47() const override { return "ja-JP"; }

    mn_adv::SaveWriteResult write_save_blob(const std::string& key, const std::string& json_payload) override {
        saves[key] = json_payload;
        return mn_adv::SaveWriteResult{true, {}};
    }
    std::optional<std::string> read_save_blob(const std::string& key) override {
        auto it = saves.find(key);
        return it == saves.end() ? std::nullopt : std::optional<std::string>(it->second);
    }
    void unlock_trophy(uint32_t trophy_id, const std::string& achievement_id) override {
        unlocked_trophies.emplace_back(trophy_id, achievement_id);
    }
    void play_bgm(const std::string& asset_path, float) override { last_bgm = asset_path; }
    void stop_bgm(float) override { last_bgm.clear(); }
    void play_sfx(const std::string& asset_path, float, float) override { last_sfx = asset_path; }
    void log_info(const std::string& message) override { logs.push_back(message); }

    std::map<std::string, std::string> saves;
    std::vector<std::pair<uint32_t, std::string>> unlocked_trophies;
    std::string last_bgm;
    std::string last_sfx;
    std::vector<std::string> logs;
};

} // namespace

int main(int argc, char** argv) {
    const std::string bundle_path =
        argc > 1 ? argv[1] : "build/console-bundle/mn_adv_bundle.json";

    mn_adv::ConsoleBundle bundle;
    std::string error;
    if (!bundle.load_from_json_file(bundle_path, error)) {
        std::cerr << "FAIL: load bundle: " << error << "\n";
        return 1;
    }

    CHECK(bundle.schema_version == 1);
    CHECK(bundle.locales.size() == 7);
    CHECK(bundle.trophies.size() >= 2); // Platinum + exported achievements
    CHECK(bundle.find_script("zh-Hans", "stage1") != nullptr);
    CHECK(bundle.find_script("ja", "stage1") != nullptr);
    CHECK(bundle.find_script("en", "stage1") != nullptr);
    CHECK(bundle.find_script("mn-Mong", "stage1") != nullptr);

    // 1. Verify platform button glyphs & 90% TV SafeZone
    auto ps5_glyphs = mn_adv::ButtonGlyphs::for_platform(mn_adv::ConsolePlatform::PlayStation, mn_adv::ConfirmButton::South);
    CHECK(std::string(ps5_glyphs.confirm) == "✕");
    CHECK(std::string(ps5_glyphs.cancel) == "○");
    CHECK(std::string(ps5_glyphs.quick_load) == "L2");
    CHECK(std::string(ps5_glyphs.tips) == "Touch Pad");
    auto ps5_east = mn_adv::ButtonGlyphs::for_platform(mn_adv::ConsolePlatform::PlayStation, mn_adv::ConfirmButton::East);
    CHECK(std::string(ps5_east.confirm) == "○");
    auto nx_glyphs = mn_adv::ButtonGlyphs::for_platform(mn_adv::ConsolePlatform::Nintendo, mn_adv::ConfirmButton::East);
    CHECK(std::string(nx_glyphs.confirm) == "A");
    CHECK(std::string(nx_glyphs.cancel) == "B");
    CHECK(std::string(nx_glyphs.quick_load) == "ZL");
    CHECK(std::string(nx_glyphs.tips) == "-");
    auto xb_glyphs = mn_adv::ButtonGlyphs::for_platform(mn_adv::ConsolePlatform::Xbox, mn_adv::ConfirmButton::South);
    CHECK(std::string(xb_glyphs.quick_load) == "LT");
    CHECK(std::string(xb_glyphs.tips) == "View");
    auto safe = mn_adv::SafeZone::compute(1920.0f, 1080.0f, 0.90f);
    CHECK(std::abs(safe.x - 96.0f) < 0.01f && std::abs(safe.y - 54.0f) < 0.01f &&
          std::abs(safe.width - 1728.0f) < 0.01f && std::abs(safe.height - 972.0f) < 0.01f);

    // 2. Step through real Stage1 script in zh-Hans & ja
    MockConsoleHost host;
    mn_adv::Session session;
    session.reset("zh-Hans", "stage1");

    int dialogue_lines = 0;
    for (int i = 0; i < 60 && !session.finished; ++i) {
        if (!session.choices.empty()) {
            CHECK(session.choose(0, bundle, &host));
        } else {
            CHECK(session.advance(bundle, &host));
            if (!session.text.empty()) ++dialogue_lines;
        }
    }
    if (dialogue_lines <= 5) {
        std::cerr << "DEBUG: script=" << session.script_name << " ip=" << session.ip
                  << " finished=" << session.finished << " wait=" << session.wait_remaining
                  << " choices=" << session.choices.size() << " text=" << session.text << "\n";
    }
    CHECK(dialogue_lines > 5);

    // 3. Verify Suspend/Resume & Controller Disconnect auto-pause
    session.handle_lifecycle(mn_adv::LifecycleEvent::Suspend, &host);
    CHECK(session.suspended);
    CHECK(!session.advance(bundle, &host));
    session.handle_lifecycle(mn_adv::LifecycleEvent::Resume, &host);
    CHECK(!session.suspended);
    session.handle_lifecycle(mn_adv::LifecycleEvent::ControllerDisconnect, &host);
    CHECK(session.paused);
    session.paused = false;

    // 4. Verify save/load JSON round-trip
    const std::string saved_json = session.serialize_save_json();
    auto write_res = host.write_save_blob("slot1", saved_json);
    CHECK(write_res.ok);
    auto loaded_blob = host.read_save_blob("slot1");
    CHECK(loaded_blob.has_value());

    mn_adv::Session restored;
    std::string restore_err;
    CHECK(restored.deserialize_save_json(*loaded_blob, restore_err));
    CHECK(restored.locale == session.locale);
    CHECK(restored.script_name == session.script_name);
    CHECK(restored.ip == session.ip);
    CHECK(restored.text == session.text);

    // 5. Verify expression evaluator
    restored.apply_assignment("affinity=10; affinity+=5");
    CHECK(restored.eval_condition("affinity >= 15 && affinity != 0"));
    CHECK(!restored.eval_condition("affinity < 10"));

    // 6. Verify offline FontAtlas + 2D DrawList (both zh-Hans horizontal & mn-Mong vertical!)
    mn_adv::FontAtlas atlas;
    {
        std::ifstream ifs(bundle_path, std::ios::binary);
        std::ostringstream ss;
        ss << ifs.rdbuf();
        mn_adv::JsonValue root;
        std::string jerr;
        CHECK(mn_adv::parse_json(ss.str(), root, jerr));
        CHECK(atlas.load_from_bundle_json(root));
    }
    CHECK(atlas.width == 2048 && atlas.height > 0);
    CHECK(atlas.glyphs.size() > 500);
    CHECK(atlas.mongolian_runs.size() > 50);

    mn_adv::UiState ui;
    mn_adv::DrawList title_dl;
    mn_adv::build_title_draw_list(atlas, "zh-Hans", ui, 1920.0f, 1080.0f, title_dl);
    CHECK(title_dl.quads.size() == 8); // bg + frame + logo + 5 buttons

    // Verify all 6 secondary overlay screens emit valid quads
    for (auto ov : {mn_adv::OverlayScreen::Pause, mn_adv::OverlayScreen::SaveLoad, mn_adv::OverlayScreen::Settings,
                    mn_adv::OverlayScreen::Backlog, mn_adv::OverlayScreen::Gallery, mn_adv::OverlayScreen::Tips}) {
        ui.overlay = ov;
        mn_adv::DrawList ov_dl;
        mn_adv::build_overlay_draw_list(bundle, atlas, session, ui, 1920.0f, 1080.0f, 0.90f, ov_dl);
        CHECK(!ov_dl.quads.empty());
    }
    ui.overlay = mn_adv::OverlayScreen::None;

    session.reveal_all_text();
    mn_adv::DrawList draw_list;
    mn_adv::build_scene_draw_list(bundle, atlas, session, 1920.0f, 1080.0f, 0.90f, draw_list, &ui);
    CHECK(draw_list.quads.size() > 5);

    mn_adv::Session mn_session;
    mn_session.reset("mn-Mong", "stage1");
    for (int i = 0; i < 15 && mn_session.text.empty() && !mn_session.finished; ++i) {
        (void)mn_session.advance(bundle, &host);
    }
    mn_adv::DrawList mn_draw_list;
    mn_adv::build_scene_draw_list(bundle, atlas, mn_session, 1920.0f, 1080.0f, 0.90f, mn_draw_list);
    CHECK(mn_draw_list.quads.size() > 5);

    // 7. Verify 48kHz stereo PCM AudioMixer
    mn_adv::AudioMixer mixer;
    std::vector<float> tone(480 * 2, 0.25f);
    mixer.play_bgm(tone, true, 0.0f);
    mixer.play_sfx(tone, 0.5f, 0.0f);
    std::vector<int16_t> out_pcm(480 * 2, 0);
    mixer.mix_i16(out_pcm.data(), 480);
    CHECK(mixer.bgm_active());
    CHECK(out_pcm[0] > 0 && out_pcm[1] > 0);

    std::cout << "PASS: mn_adv_console_tests verified "
              << bundle.locales.size() << " locales, "
              << bundle.trophies.size() << " trophies, "
              << atlas.glyphs.size() << " glyphs, "
              << atlas.mongolian_runs.size() << " Mongolian runs, "
              << draw_list.quads.size() << " zh quads, "
              << mn_draw_list.quads.size() << " mn quads, 48kHz PCM mixer.\n";
    return 0;
}
