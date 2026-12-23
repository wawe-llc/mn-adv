#pragma once

#include <cstdint>
#include <optional>
#include <string>
#include <vector>

namespace mn_adv {

enum class ConsolePlatform {
    Desktop,
    PlayStation,
    Xbox,
    Nintendo,
};

enum class ConfirmButton {
    South, // PlayStation Cross, Xbox A, Nintendo B
    East,  // PlayStation Circle, Xbox B, Nintendo A
};

enum class GamepadButton {
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Confirm,
    Cancel,
    West,   // PlayStation Square, Xbox X, Nintendo Y (Hide/Show dialogue)
    North,  // PlayStation Triangle, Xbox Y, Nintendo X (Toggle Auto)
    L1,     // Backlog
    R1,     // Quick Save
    L2,     // Quick Load
    R2,     // Hold Skip
    Select, // Tips / Glossary
    Options // Pause / Back
};

enum class LifecycleEvent {
    Suspend,              // Console rest/sleep/suspend lifecycle event
    Resume,               // Restore audio & timers without jumping dialogue
    ControllerDisconnect, // Auto-pause story when active controller disconnects
    UserSignedOut,        // Lock remote writes & return to Title on sign-out
};

struct Rect {
    float x = 0.0f;
    float y = 0.0f;
    float width = 0.0f;
    float height = 0.0f;
};

struct SafeZone {
    // 90% TV safe area (5% margin on each edge) for overscan-safe console UI.
    static Rect compute(float screen_w, float screen_h, float ratio = 0.90f) {
        const float margin_x = screen_w * (1.0f - ratio) * 0.5f;
        const float margin_y = screen_h * (1.0f - ratio) * 0.5f;
        return Rect{margin_x, margin_y, screen_w * ratio, screen_h * ratio};
    }
};

struct ButtonGlyphs {
    const char* confirm = "A";
    const char* cancel = "B";
    const char* hide_ui = "X";
    const char* auto_play = "Y";
    const char* backlog = "LB";
    const char* quick_save = "RB";
    const char* quick_load = "LT";
    const char* skip_hold = "RT";
    const char* tips = "View";
    const char* pause = "Menu";

    static ButtonGlyphs for_platform(ConsolePlatform platform, ConfirmButton confirm_btn) {
        switch (platform) {
            case ConsolePlatform::PlayStation: {
                const bool east_confirm = (confirm_btn == ConfirmButton::East);
                return ButtonGlyphs{
                    east_confirm ? "○" : "✕",
                    east_confirm ? "✕" : "○",
                    "□",
                    "△",
                    "L1",
                    "R1",
                    "L2",
                    "R2",
                    "Touch Pad",
                    "OPTIONS",
                };
            }
            case ConsolePlatform::Nintendo: {
                const bool east_confirm = (confirm_btn == ConfirmButton::East);
                return ButtonGlyphs{
                    east_confirm ? "A" : "B",
                    east_confirm ? "B" : "A",
                    "Y",
                    "X",
                    "L",
                    "R",
                    "ZL",
                    "ZR",
                    "-",
                    "+",
                };
            }
            case ConsolePlatform::Xbox:
            case ConsolePlatform::Desktop:
            default:
                return ButtonGlyphs{"A", "B", "X", "Y", "LB", "RB", "LT", "RT", "View", "Menu"};
        }
    }
};

struct SaveWriteResult {
    bool ok = false;
    std::string error_code; // Surface platform error codes cleanly to UI
};

// Platform-specific thin shell implements this interface:
//   - Desktop: SDL/winit/windowing + audio + filesystem
//   - Console: Vendor graphics, audio, pad, save-data, trophy & user services
class PlatformHost {
public:
    virtual ~PlatformHost() = default;

    virtual ConsolePlatform platform() const = 0;
    virtual ConfirmButton system_confirm_button() const = 0;
    virtual std::string system_locale_bcp47() const = 0;

    virtual SaveWriteResult write_save_blob(const std::string& key, const std::string& json_payload) = 0;
    virtual std::optional<std::string> read_save_blob(const std::string& key) = 0;

    virtual void unlock_trophy(uint32_t trophy_id, const std::string& achievement_id) = 0;
    virtual void play_bgm(const std::string& asset_path, float fade_seconds) = 0;
    virtual void stop_bgm(float fade_seconds) = 0;
    virtual void play_sfx(const std::string& asset_path, float volume, float delay_seconds) = 0;
    virtual void log_info(const std::string& message) = 0;
};

} // namespace mn_adv
