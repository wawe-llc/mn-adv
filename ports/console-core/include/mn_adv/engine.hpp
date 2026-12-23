#pragma once

#include "mn_adv/json.hpp"
#include "mn_adv/platform.hpp"

#include <cstdint>
#include <map>
#include <optional>
#include <set>
#include <string>
#include <utility>
#include <vector>

namespace mn_adv {

struct LocaleInfo {
    std::string code;
    std::string label;
    bool vertical = false;
};

struct ScriptCommand {
    std::string name;
    std::vector<std::string> positional;
    std::vector<std::pair<std::string, std::string>> named;

    std::optional<std::string> first_positional() const {
        return positional.empty() ? std::nullopt : std::optional<std::string>(positional.front());
    }
    std::optional<std::string> get_named(const std::string& key) const;
};

enum class ScriptLineKind {
    Label,
    Text,
    Cmd,
};

struct ScriptLine {
    ScriptLineKind kind = ScriptLineKind::Text;
    std::string label_name;
    std::optional<std::string> speaker;
    std::string text;
    ScriptCommand cmd;
};

struct Script {
    std::map<std::string, size_t> labels;
    std::vector<ScriptLine> lines;
};

struct TipEntry {
    std::string id;
    std::string title;
    std::string category;
    std::string body;
};

struct TrophyEntry {
    uint32_t trophy_id = 0;
    std::string id;
    std::string xbox_id;
    uint32_t gamerscore = 0;
    std::string trophy_grade;
    uint32_t trophy_points = 0;
    std::string title;
    std::string description;
    bool hidden = false;
};

struct ConsoleBundle {
    uint32_t schema_version = 0;
    std::vector<LocaleInfo> locales;
    // locale_code -> lowercase script name -> Script
    std::map<std::string, std::map<std::string, Script>> scripts;
    std::map<std::string, std::string> backgrounds;
    std::map<std::string, std::string> characters;
    std::map<std::string, bool> character_baked_right;
    std::map<std::string, std::string> audio;
    std::vector<std::pair<std::string, std::string>> audio_tracks;
    std::map<std::string, std::string> sfx;
    std::map<std::string, std::map<std::string, std::string>> character_names;
    std::map<std::string, std::map<std::string, std::string>> bgm_names;
    std::map<std::string, std::vector<TipEntry>> tips;
    std::vector<TrophyEntry> trophies;

    bool load_from_json_file(const std::string& path, std::string& error);
    bool load_from_json_string(const std::string& json_text, std::string& error);
    const Script* find_script(const std::string& locale_code, const std::string& name) const;
    const TrophyEntry* find_trophy_by_id(const std::string& achievement_id) const;
    std::string resolve_speaker_name(const std::string& locale_code, const std::string& speaker_id) const;
};

struct VarValue {
    enum class Kind { Bool, Number, String };
    Kind kind = Kind::Number;
    bool bool_val = false;
    double num_val = 0.0;
    std::string str_val;

    static VarValue from_bool(bool b) { return VarValue{Kind::Bool, b, b ? 1.0 : 0.0, b ? "true" : "false"}; }
    static VarValue from_number(double n) { return VarValue{Kind::Number, n != 0.0, n, {}}; }
    static VarValue from_string(std::string s) { return VarValue{Kind::String, !s.empty(), 0.0, std::move(s)}; }

    bool truthy() const;
    std::string to_display_string() const;
};

struct ActorState {
    std::string id;
    std::string appearance = "normal";
    float pos_x = 50.0f;
    float pos_y = 0.0f;
    float scale = 1.0f;
    bool flip_x = false;
    uint32_t tint_rgba = 0xFFFFFFFFu;
    bool visible = true;
};

struct ChoiceState {
    std::string summary;
    std::string goto_target;
    std::string set_expr;
};

struct IfFrame {
    bool parent_active = true;
    bool branch_taken = false;
    bool currently_active = true;
};

struct HistoryEntry {
    std::optional<std::string> speaker;
    std::string text;
};

struct Session {
    std::string locale = "zh-Hans";
    std::string script_name = "stage1";
    size_t ip = 0;
    std::map<std::string, VarValue> variables;
    std::optional<std::string> background;
    std::string background_transition = "Fade";
    std::vector<ActorState> actors;
    std::optional<std::string> speaker;
    std::string text;
    float text_reveal_chars = 0.0f;
    float text_speed = 45.0f;
    std::vector<ChoiceState> choices;
    std::vector<HistoryEntry> history;
    std::set<std::string> unlocked;
    std::vector<IfFrame> if_stack;
    bool printer_visible = true;
    float wait_remaining = 0.0f;
    bool auto_mode = false;
    bool skip_mode = false;
    bool paused = false;
    bool suspended = false;
    std::optional<std::string> bgm;
    bool finished = false;

    void reset(const std::string& locale_code, const std::string& start_script);

    // Advances the visual novel until the next dialogue line, choice list, wait, or script end.
    // Returns true if state advanced; false if blocked (paused/suspended/choices/finished).
    bool advance(const ConsoleBundle& bundle, PlatformHost* host = nullptr);
    bool choose(size_t index, const ConsoleBundle& bundle, PlatformHost* host = nullptr);
    void tick(float dt_seconds, const ConsoleBundle& bundle, PlatformHost* host = nullptr);
    void handle_lifecycle(LifecycleEvent event, PlatformHost* host = nullptr);
    bool is_text_fully_revealed() const;
    void reveal_all_text();
    std::string visible_text() const;

    std::string serialize_save_json() const;
    bool deserialize_save_json(const std::string& json_text, std::string& error);

    bool eval_condition(const std::string& expr) const;
    void apply_assignment(const std::string& expr);
    std::string interpolate_text(const std::string& raw) const;

private:
    bool is_executing() const;
    void jump_to(const ConsoleBundle& bundle, const std::string& target);
    void unlock_achievement(const ConsoleBundle& bundle, const std::string& id, PlatformHost* host);
};

} // namespace mn_adv
