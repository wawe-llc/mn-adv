#include "mn_adv/engine.hpp"

#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <sstream>

namespace mn_adv {

namespace {

std::string to_lower(std::string s) {
    std::transform(s.begin(), s.end(), s.begin(), [](unsigned char c) {
        return static_cast<char>(std::tolower(c));
    });
    return s;
}

std::string trim(const std::string& s) {
    size_t start = 0;
    while (start < s.size() && std::isspace(static_cast<unsigned char>(s[start]))) ++start;
    size_t end = s.size();
    while (end > start && std::isspace(static_cast<unsigned char>(s[end - 1]))) --end;
    return s.substr(start, end - start);
}

bool iequals(const std::string& a, const std::string& b) {
    if (a.size() != b.size()) return false;
    for (size_t i = 0; i < a.size(); ++i) {
        if (std::tolower(static_cast<unsigned char>(a[i])) !=
            std::tolower(static_cast<unsigned char>(b[i]))) {
            return false;
        }
    }
    return true;
}

std::string strip_quotes(const std::string& raw) {
    std::string s = trim(raw);
    if (s.size() >= 2 && ((s.front() == '"' && s.back() == '"') ||
                          (s.front() == '\'' && s.back() == '\''))) {
        return s.substr(1, s.size() - 2);
    }
    return s;
}

bool try_parse_double(const std::string& s, double& out) {
    if (s.empty()) return false;
    char* end = nullptr;
    out = std::strtod(s.c_str(), &end);
    return end != s.c_str() && *end == '\0';
}

VarValue eval_atom(const std::string& raw, const std::map<std::string, VarValue>& vars) {
    std::string s = trim(raw);
    if (s.empty()) return VarValue::from_number(0.0);
    if (iequals(s, "true")) return VarValue::from_bool(true);
    if (iequals(s, "false")) return VarValue::from_bool(false);
    if (s.size() >= 2 && ((s.front() == '"' && s.back() == '"') ||
                          (s.front() == '\'' && s.back() == '\''))) {
        return VarValue::from_string(s.substr(1, s.size() - 2));
    }
    double num = 0.0;
    if (try_parse_double(s, num)) {
        return VarValue::from_number(num);
    }
    auto it = vars.find(s);
    if (it != vars.end()) return it->second;
    // Case-insensitive variable fallback
    for (const auto& [k, v] : vars) {
        if (iequals(k, s)) return v;
    }
    return VarValue::from_number(0.0);
}

int compare_values(const VarValue& lhs, const VarValue& rhs) {
    if (lhs.kind == VarValue::Kind::String || rhs.kind == VarValue::Kind::String) {
        const std::string a = lhs.to_display_string();
        const std::string b = rhs.to_display_string();
        if (a < b) return -1;
        if (a > b) return 1;
        return 0;
    }
    const double a = lhs.kind == VarValue::Kind::Bool ? (lhs.bool_val ? 1.0 : 0.0) : lhs.num_val;
    const double b = rhs.kind == VarValue::Kind::Bool ? (rhs.bool_val ? 1.0 : 0.0) : rhs.num_val;
    if (std::abs(a - b) < 1e-6) return 0;
    return a < b ? -1 : 1;
}

bool find_top_level_op(const std::string& expr, const std::string& op, size_t& out_pos) {
    int depth = 0;
    bool in_quote = false;
    char quote_char = 0;
    for (size_t i = 0; i + op.size() <= expr.size(); ++i) {
        char c = expr[i];
        if (in_quote) {
            if (c == quote_char) in_quote = false;
            continue;
        }
        if (c == '"' || c == '\'') {
            in_quote = true;
            quote_char = c;
            continue;
        }
        if (c == '(') { ++depth; continue; }
        if (c == ')') { if (depth > 0) --depth; continue; }
        if (depth == 0 && expr.compare(i, op.size(), op) == 0) {
            out_pos = i;
            return true;
        }
    }
    return false;
}

} // namespace

std::optional<std::string> ScriptCommand::get_named(const std::string& key) const {
    for (const auto& [k, v] : named) {
        if (iequals(k, key)) return v;
    }
    return std::nullopt;
}

bool VarValue::truthy() const {
    switch (kind) {
        case Kind::Bool: return bool_val;
        case Kind::Number: return std::abs(num_val) > 1e-9;
        case Kind::String: return !str_val.empty() && !iequals(str_val, "false") && str_val != "0";
    }
    return false;
}

std::string VarValue::to_display_string() const {
    switch (kind) {
        case Kind::Bool: return bool_val ? "true" : "false";
        case Kind::Number:
            if (std::floor(num_val) == num_val) {
                return std::to_string(static_cast<int64_t>(num_val));
            }
            return std::to_string(num_val);
        case Kind::String: return str_val;
    }
    return {};
}

bool ConsoleBundle::load_from_json_file(const std::string& path, std::string& error) {
    std::ifstream file(path, std::ios::binary);
    if (!file) {
        error = "failed to open bundle file: " + path;
        return false;
    }
    std::ostringstream ss;
    ss << file.rdbuf();
    return load_from_json_string(ss.str(), error);
}

bool ConsoleBundle::load_from_json_string(const std::string& json_text, std::string& error) {
    JsonValue root;
    if (!parse_json(json_text, root, error)) {
        return false;
    }
    if (!root.is_object()) {
        error = "bundle root must be a json object";
        return false;
    }
    if (const auto* v = root.get("schema_version")) {
        schema_version = static_cast<uint32_t>(v->as_int(0));
    }
    if (schema_version != 1) {
        error = "unsupported bundle schema_version";
        return false;
    }

    locales.clear();
    if (const auto* locs = root.get("locales"); locs && locs->is_array()) {
        for (const auto& item : locs->as_array()) {
            LocaleInfo info;
            if (const auto* c = item.get("code")) info.code = c->as_string();
            if (const auto* l = item.get("label")) info.label = l->as_string();
            if (const auto* v = item.get("vertical")) info.vertical = v->as_bool();
            locales.push_back(std::move(info));
        }
    }

    scripts.clear();
    if (const auto* sc = root.get("scripts"); sc && sc->is_object()) {
        for (const auto& [loc_code, loc_scripts] : sc->as_object()) {
            if (!loc_scripts.is_object()) continue;
            auto& loc_map = scripts[loc_code];
            for (const auto& [script_name, script_val] : loc_scripts.as_object()) {
                Script script;
                if (const auto* labels = script_val.get("labels"); labels && labels->is_object()) {
                    for (const auto& [lbl, idx] : labels->as_object()) {
                        script.labels[lbl] = static_cast<size_t>(idx.as_int(0));
                    }
                }
                if (const auto* lines = script_val.get("lines"); lines && lines->is_array()) {
                    script.lines.reserve(lines->as_array().size());
                    for (const auto& line_val : lines->as_array()) {
                        ScriptLine line;
                        const std::string kind = line_val.get("kind") ? line_val.get("kind")->as_string() : "";
                        if (kind == "label") {
                            line.kind = ScriptLineKind::Label;
                            if (const auto* n = line_val.get("name")) line.label_name = n->as_string();
                        } else if (kind == "text") {
                            line.kind = ScriptLineKind::Text;
                            if (const auto* sp = line_val.get("speaker"); sp && sp->is_string()) {
                                line.speaker = sp->as_string();
                            }
                            if (const auto* tx = line_val.get("text")) line.text = tx->as_string();
                        } else if (kind == "cmd") {
                            line.kind = ScriptLineKind::Cmd;
                            if (const auto* n = line_val.get("name")) line.cmd.name = n->as_string();
                            if (const auto* pos = line_val.get("pos"); pos && pos->is_array()) {
                                for (const auto& p : pos->as_array()) {
                                    line.cmd.positional.push_back(p.as_string());
                                }
                            }
                            if (const auto* named = line_val.get("named"); named && named->is_array()) {
                                for (const auto& pair_val : named->as_array()) {
                                    const auto& arr = pair_val.as_array();
                                    if (arr.size() == 2) {
                                        line.cmd.named.emplace_back(arr[0].as_string(), arr[1].as_string());
                                    }
                                }
                            }
                        }
                        script.lines.push_back(std::move(line));
                    }
                }
                loc_map[to_lower(script_name)] = std::move(script);
            }
        }
    }

    auto read_string_map = [](const JsonValue* parent, const char* key, std::map<std::string, std::string>& out) {
        out.clear();
        if (!parent) return;
        const auto* m = parent->get(key);
        if (!m || !m->is_object()) return;
        for (const auto& [k, v] : m->as_object()) {
            out[k] = v.as_string();
        }
    };

    if (const auto* assets = root.get("assets"); assets && assets->is_object()) {
        read_string_map(assets, "backgrounds", backgrounds);
        read_string_map(assets, "characters", characters);
        read_string_map(assets, "audio", audio);
        read_string_map(assets, "sfx", sfx);
        character_baked_right.clear();
        if (const auto* br = assets->get("character_baked_right"); br && br->is_object()) {
            for (const auto& [k, v] : br->as_object()) {
                character_baked_right[k] = v.as_bool();
            }
        }
        audio_tracks.clear();
        if (const auto* tracks = assets->get("audio_tracks"); tracks && tracks->is_array()) {
            for (const auto& pair_val : tracks->as_array()) {
                const auto& arr = pair_val.as_array();
                if (arr.size() == 2) {
                    audio_tracks.emplace_back(arr[0].as_string(), arr[1].as_string());
                }
            }
        }
    }

    character_names.clear();
    if (const auto* cn = root.get("character_names"); cn && cn->is_object()) {
        for (const auto& [loc, m] : cn->as_object()) {
            if (!m.is_object()) continue;
            for (const auto& [id, name] : m.as_object()) {
                character_names[loc][id] = name.as_string();
            }
        }
    }

    bgm_names.clear();
    if (const auto* bn = root.get("bgm_names"); bn && bn->is_object()) {
        for (const auto& [loc, m] : bn->as_object()) {
            if (!m.is_object()) continue;
            for (const auto& [id, name] : m.as_object()) {
                bgm_names[loc][id] = name.as_string();
            }
        }
    }

    tips.clear();
    if (const auto* tp = root.get("tips"); tp && tp->is_object()) {
        for (const auto& [loc, arr] : tp->as_object()) {
            if (!arr.is_array()) continue;
            auto& dst = tips[loc];
            for (const auto& item : arr.as_array()) {
                TipEntry entry;
                if (const auto* v = item.get("id")) entry.id = v->as_string();
                if (const auto* v = item.get("title")) entry.title = v->as_string();
                if (const auto* v = item.get("category")) entry.category = v->as_string();
                if (const auto* v = item.get("body")) entry.body = v->as_string();
                dst.push_back(std::move(entry));
            }
        }
    }

    trophies.clear();
    if (const auto* tr = root.get("trophies"); tr && tr->is_array()) {
        for (const auto& item : tr->as_array()) {
            TrophyEntry t;
            if (const auto* v = item.get("trophy_id")) t.trophy_id = static_cast<uint32_t>(v->as_int());
            if (const auto* v = item.get("id")) t.id = v->as_string();
            if (const auto* v = item.get("xbox_id")) t.xbox_id = v->as_string();
            if (const auto* v = item.get("gamerscore")) t.gamerscore = static_cast<uint32_t>(v->as_int());
            if (const auto* v = item.get("trophy_grade")) t.trophy_grade = v->as_string();
            if (const auto* v = item.get("trophy_points")) t.trophy_points = static_cast<uint32_t>(v->as_int());
            if (const auto* v = item.get("title")) t.title = v->as_string();
            if (const auto* v = item.get("description")) t.description = v->as_string();
            if (const auto* v = item.get("hidden")) t.hidden = v->as_bool();
            trophies.push_back(std::move(t));
        }
    }

    return true;
}

const Script* ConsoleBundle::find_script(const std::string& locale_code, const std::string& name) const {
    auto loc_it = scripts.find(locale_code);
    if (loc_it == scripts.end()) {
        loc_it = scripts.find("zh-Hans");
        if (loc_it == scripts.end()) return nullptr;
    }
    auto sc_it = loc_it->second.find(to_lower(name));
    if (sc_it != loc_it->second.end()) return &sc_it->second;
    if (locale_code != "zh-Hans") {
        auto zh_it = scripts.find("zh-Hans");
        if (zh_it != scripts.end()) {
            auto fb = zh_it->second.find(to_lower(name));
            if (fb != zh_it->second.end()) return &fb->second;
        }
    }
    return nullptr;
}

const TrophyEntry* ConsoleBundle::find_trophy_by_id(const std::string& achievement_id) const {
    for (const auto& t : trophies) {
        if (iequals(t.id, achievement_id)) return &t;
    }
    return nullptr;
}

std::string ConsoleBundle::resolve_speaker_name(const std::string& locale_code, const std::string& speaker_id) const {
    auto loc_it = character_names.find(locale_code);
    if (loc_it != character_names.end()) {
        auto it = loc_it->second.find(speaker_id);
        if (it != loc_it->second.end()) return it->second;
    }
    return speaker_id;
}

void Session::reset(const std::string& locale_code, const std::string& start_script) {
    locale = locale_code;
    script_name = to_lower(start_script);
    ip = 0;
    variables.clear();
    background.reset();
    background_transition = "Fade";
    actors.clear();
    speaker.reset();
    text.clear();
    text_reveal_chars = 0.0f;
    choices.clear();
    history.clear();
    if_stack.clear();
    printer_visible = true;
    wait_remaining = 0.0f;
    auto_mode = false;
    skip_mode = false;
    paused = false;
    suspended = false;
    bgm.reset();
    finished = false;
}

bool Session::is_executing() const {
    return if_stack.empty() || if_stack.back().currently_active;
}

bool Session::eval_condition(const std::string& raw) const {
    std::string expr = trim(raw);
    if (expr.empty()) return false;
    while (expr.size() >= 2 && expr.front() == '(' && expr.back() == ')') {
        int depth = 0;
        bool wraps_all = true;
        for (size_t i = 0; i + 1 < expr.size(); ++i) {
            if (expr[i] == '(') ++depth;
            else if (expr[i] == ')') --depth;
            if (depth == 0) {
                wraps_all = false;
                break;
            }
        }
        if (wraps_all) expr = trim(expr.substr(1, expr.size() - 2));
        else break;
    }

    size_t pos = 0;
    if (find_top_level_op(expr, "||", pos)) {
        return eval_condition(expr.substr(0, pos)) || eval_condition(expr.substr(pos + 2));
    }
    if (find_top_level_op(expr, "&&", pos)) {
        return eval_condition(expr.substr(0, pos)) && eval_condition(expr.substr(pos + 2));
    }
    if (!expr.empty() && expr[0] == '!') {
        return !eval_condition(expr.substr(1));
    }

    static const std::vector<std::string> cmp_ops = {"==", "!=", ">=", "<=", ">", "<"};
    for (const auto& op : cmp_ops) {
        if (find_top_level_op(expr, op, pos)) {
            VarValue lhs = eval_atom(expr.substr(0, pos), variables);
            VarValue rhs = eval_atom(expr.substr(pos + op.size()), variables);
            int cmp = compare_values(lhs, rhs);
            if (op == "==") return cmp == 0;
            if (op == "!=") return cmp != 0;
            if (op == ">=") return cmp >= 0;
            if (op == "<=") return cmp <= 0;
            if (op == ">") return cmp > 0;
            if (op == "<") return cmp < 0;
        }
    }

    return eval_atom(expr, variables).truthy();
}

void Session::apply_assignment(const std::string& raw) {
    // Support comma- or semicolon-separated assignments like "a=1;b+=2"
    std::string current;
    bool in_quote = false;
    auto flush_one = [&](const std::string& stmt_raw) {
        std::string stmt = trim(stmt_raw);
        if (stmt.empty()) return;
        for (const char* op : {"+=", "-=", "="}) {
            size_t pos = stmt.find(op);
            if (pos == std::string::npos) continue;
            std::string lhs = trim(stmt.substr(0, pos));
            std::string rhs = trim(stmt.substr(pos + std::char_traits<char>::length(op)));
            if (lhs.empty()) return;
            VarValue rv = eval_atom(rhs, variables);
            if (std::string(op) == "=") {
                variables[lhs] = rv;
            } else {
                double cur = 0.0;
                auto it = variables.find(lhs);
                if (it != variables.end() && it->second.kind == VarValue::Kind::Number) {
                    cur = it->second.num_val;
                }
                double delta = rv.kind == VarValue::Kind::Number ? rv.num_val : 0.0;
                variables[lhs] = VarValue::from_number(std::string(op) == "+=" ? cur + delta : cur - delta);
            }
            return;
        }
    };

    for (char c : raw) {
        if (c == '"') in_quote = !in_quote;
        if (!in_quote && (c == ';' || c == ',')) {
            flush_one(current);
            current.clear();
        } else {
            current.push_back(c);
        }
    }
    flush_one(current);
}

std::string Session::interpolate_text(const std::string& raw) const {
    std::string out;
    out.reserve(raw.size());
    size_t i = 0;
    while (i < raw.size()) {
        if (raw[i] == '{') {
            size_t close = raw.find('}', i + 1);
            if (close != std::string::npos) {
                std::string key = trim(raw.substr(i + 1, close - i - 1));
                auto it = variables.find(key);
                if (it != variables.end()) {
                    out += it->second.to_display_string();
                    i = close + 1;
                    continue;
                }
            }
        }
        out.push_back(raw[i++]);
    }
    return out;
}

void Session::jump_to(const ConsoleBundle& bundle, const std::string& target) {
    std::string cleaned = strip_quotes(target);
    if (cleaned.empty()) return;
    size_t dot = cleaned.find('.');
    std::string target_script = script_name;
    std::string target_label;
    if (dot != std::string::npos) {
        if (dot > 0) target_script = to_lower(cleaned.substr(0, dot));
        target_label = cleaned.substr(dot + 1);
    } else {
        // Could be a script name or a label in the current script
        const Script* cur = bundle.find_script(locale, script_name);
        if (cur && cur->labels.count(cleaned)) {
            target_label = cleaned;
        } else {
            target_script = to_lower(cleaned);
        }
    }

    script_name = target_script;
    if_stack.clear();
    const Script* next = bundle.find_script(locale, script_name);
    if (!next) {
        finished = true;
        return;
    }
    if (!target_label.empty()) {
        auto it = next->labels.find(target_label);
        ip = (it != next->labels.end()) ? it->second : 0;
    } else {
        ip = 0;
    }
}

void Session::unlock_achievement(const ConsoleBundle& bundle, const std::string& id, PlatformHost* host) {
    std::string key = strip_quotes(id);
    if (key.empty()) return;
    const bool inserted = unlocked.insert(key).second;
    if (!inserted || !host) return;

    if (const TrophyEntry* t = bundle.find_trophy_by_id(key)) {
        host->unlock_trophy(t->trophy_id, t->id);
    }
    // Auto-check PS5 Platinum (trophy_id == 0): unlocked once all non-platinum trophies are earned.
    size_t non_plat_total = 0;
    size_t non_plat_unlocked = 0;
    for (const auto& t : bundle.trophies) {
        if (t.trophy_grade == "platinum") continue;
        ++non_plat_total;
        if (unlocked.count(t.id)) ++non_plat_unlocked;
    }
    if (non_plat_total > 0 && non_plat_unlocked == non_plat_total) {
        if (unlocked.insert("ACH_PLATINUM").second) {
            host->unlock_trophy(0, "ACH_PLATINUM");
        }
    }
}

bool Session::advance(const ConsoleBundle& bundle, PlatformHost* host) {
    if (paused || suspended || finished || !choices.empty()) {
        return false;
    }
    wait_remaining = 0.0f;

    const Script* script = bundle.find_script(locale, script_name);
    if (!script) {
        finished = true;
        return false;
    }

    while (ip < script->lines.size()) {
        const ScriptLine& line = script->lines[ip++];

        if (line.kind == ScriptLineKind::Label) {
            continue;
        }

        if (line.kind == ScriptLineKind::Cmd) {
            const std::string cmd_name = to_lower(line.cmd.name);
            if (cmd_name == "if") {
                bool parent = is_executing();
                bool cond = parent && eval_condition(line.cmd.first_positional().value_or(""));
                if_stack.push_back(IfFrame{parent, cond, cond});
                continue;
            }
            if (cmd_name == "elseif") {
                if (!if_stack.empty()) {
                    auto& top = if_stack.back();
                    if (top.parent_active && !top.branch_taken &&
                        eval_condition(line.cmd.first_positional().value_or(""))) {
                        top.branch_taken = true;
                        top.currently_active = true;
                    } else {
                        top.currently_active = false;
                    }
                }
                continue;
            }
            if (cmd_name == "else") {
                if (!if_stack.empty()) {
                    auto& top = if_stack.back();
                    top.currently_active = top.parent_active && !top.branch_taken;
                    top.branch_taken = true;
                }
                continue;
            }
            if (cmd_name == "endif") {
                if (!if_stack.empty()) if_stack.pop_back();
                continue;
            }

            if (!is_executing()) continue;

            // Inline `if:` guard supported on script commands
            if (auto guard = line.cmd.get_named("if")) {
                if (!eval_condition(*guard)) continue;
            }

            if (cmd_name == "set") {
                if (auto expr = line.cmd.first_positional()) apply_assignment(*expr);
            } else if (cmd_name == "goto") {
                if (auto tgt = line.cmd.first_positional()) {
                    jump_to(bundle, *tgt);
                    script = bundle.find_script(locale, script_name);
                    if (!script) {
                        finished = true;
                        return true;
                    }
                }
            } else if (cmd_name == "back" || cmd_name == "bg") {
                if (auto bg = line.cmd.first_positional()) {
                    background = strip_quotes(*bg);
                }
                if (auto tr = line.cmd.get_named("transition")) {
                    background_transition = strip_quotes(*tr);
                }
            } else if (cmd_name == "char") {
                if (auto spec = line.cmd.first_positional()) {
                    std::string id = strip_quotes(*spec);
                    std::string appearance = "normal";
                    if (size_t dot = id.find('.'); dot != std::string::npos) {
                        appearance = id.substr(dot + 1);
                        id = id.substr(0, dot);
                    }
                    auto it = std::find_if(actors.begin(), actors.end(), [&](const ActorState& a) {
                        return iequals(a.id, id);
                    });
                    if (it == actors.end()) {
                        actors.push_back(ActorState{id, appearance, 50.0f, 0.0f, 1.0f, false, 0xFFFFFFFFu, true});
                        it = std::prev(actors.end());
                    } else {
                        it->appearance = appearance;
                        it->visible = true;
                    }
                    if (auto pos_str = line.cmd.get_named("pos").has_value()
                                           ? line.cmd.get_named("pos")
                                           : line.cmd.get_named("position")) {
                        std::string ps = strip_quotes(*pos_str);
                        size_t comma = ps.find(',');
                        if (comma != std::string::npos) {
                            double px = 50.0, py = 0.0;
                            if (try_parse_double(trim(ps.substr(0, comma)), px)) it->pos_x = static_cast<float>(px);
                            if (try_parse_double(trim(ps.substr(comma + 1)), py)) it->pos_y = static_cast<float>(py);
                        } else {
                            double px = 50.0;
                            if (try_parse_double(ps, px)) it->pos_x = static_cast<float>(px);
                        }
                    }
                    if (auto sc_str = line.cmd.get_named("scale")) {
                        double sc = 1.0;
                        if (try_parse_double(strip_quotes(*sc_str), sc) && sc > 0.05) {
                            it->scale = static_cast<float>(sc);
                        }
                    }
                    if (auto look_str = line.cmd.get_named("look")) {
                        std::string lk = to_lower(strip_quotes(*look_str));
                        bool baked_right = false;
                        auto br_it = bundle.character_baked_right.find(id);
                        if (br_it != bundle.character_baked_right.end()) baked_right = br_it->second;
                        if (lk == "right") it->flip_x = !baked_right;
                        else if (lk == "left") it->flip_x = baked_right;
                    }
                    if (auto vis = line.cmd.get_named("visible")) {
                        it->visible = !iequals(*vis, "false");
                    }
                }
            } else if (cmd_name == "hidechars" || cmd_name == "hideall") {
                for (auto& a : actors) a.visible = false;
            } else if (cmd_name == "hideprinter") {
                printer_visible = false;
            } else if (cmd_name == "showprinter") {
                printer_visible = true;
            } else if (cmd_name == "bgm") {
                if (auto track = line.cmd.first_positional()) {
                    bgm = strip_quotes(*track);
                    float fade = 0.0f;
                    if (auto f = line.cmd.get_named("fade")) fade = std::strtof(f->c_str(), nullptr);
                    if (host) host->play_bgm(*bgm, fade);
                }
            } else if (cmd_name == "stopbgm") {
                bgm.reset();
                float fade = 0.0f;
                if (auto f = line.cmd.get_named("fade")) fade = std::strtof(f->c_str(), nullptr);
                if (host) host->stop_bgm(fade);
            } else if (cmd_name == "sfx") {
                if (auto clip = line.cmd.first_positional()) {
                    float vol = 1.0f;
                    if (auto v = line.cmd.get_named("volume")) vol = std::strtof(v->c_str(), nullptr);
                    if (host) host->play_sfx(strip_quotes(*clip), vol, 0.0f);
                }
            } else if (cmd_name == "choice") {
                ChoiceState ch;
                ch.summary = interpolate_text(strip_quotes(line.cmd.first_positional().value_or("")));
                ch.goto_target = strip_quotes(line.cmd.get_named("goto").value_or(""));
                ch.set_expr = strip_quotes(line.cmd.get_named("set").value_or(""));
                choices.push_back(std::move(ch));
            } else if (cmd_name == "stop") {
                if (!choices.empty()) return true;
            } else if (cmd_name == "wait") {
                if (auto sec = line.cmd.first_positional()) {
                    double d = 0.0;
                    if (try_parse_double(*sec, d) && d > 0.0) {
                        wait_remaining = static_cast<float>(d);
                        return true;
                    }
                }
            } else if (cmd_name == "ach" || cmd_name == "achievement") {
                if (auto id = line.cmd.first_positional()) {
                    unlock_achievement(bundle, *id, host);
                }
            } else if (cmd_name == "unlock") {
                if (auto id = line.cmd.first_positional()) {
                    unlocked.insert(strip_quotes(*id));
                }
            } else if (cmd_name == "title") {
                finished = true;
                return true;
            }
            continue;
        }

        // ScriptLineKind::Text
        if (!is_executing()) continue;
        if (!choices.empty()) {
            // Reached text after choices without an explicit @stop: rewind and present choices.
            --ip;
            return true;
        }

        speaker = line.speaker;
        text = interpolate_text(line.text);
        text_reveal_chars = 0.0f;
        printer_visible = true;
        history.push_back(HistoryEntry{speaker, text});
        if (history.size() > 100) {
            history.erase(history.begin());
        }
        return true;
    }

    if (!choices.empty()) return true;
    finished = true;
    return true;
}

bool Session::choose(size_t index, const ConsoleBundle& bundle, PlatformHost* host) {
    if (paused || suspended || index >= choices.size()) return false;
    ChoiceState picked = choices[index];
    choices.clear();
    if (!picked.set_expr.empty()) {
        apply_assignment(picked.set_expr);
    }
    if (!picked.goto_target.empty()) {
        jump_to(bundle, picked.goto_target);
    }
    return advance(bundle, host);
}

void Session::tick(float dt_seconds, const ConsoleBundle& bundle, PlatformHost* host) {
    if (paused || suspended || finished) return;
    if (wait_remaining > 0.0f) {
        wait_remaining -= dt_seconds;
        if (wait_remaining <= 0.0f) {
            wait_remaining = 0.0f;
            advance(bundle, host);
        }
    } else if (!text.empty()) {
        text_reveal_chars += dt_seconds * text_speed;
    }
}

bool Session::is_text_fully_revealed() const {
    if (text.empty()) return true;
    size_t cp_count = 0;
    for (unsigned char c : text) {
        if ((c & 0xC0u) != 0x80u) ++cp_count;
    }
    return text_reveal_chars >= static_cast<float>(cp_count);
}

void Session::reveal_all_text() {
    text_reveal_chars = static_cast<float>(text.size() + 1);
}

std::string Session::visible_text() const {
    if (text.empty()) return {};
    size_t target = static_cast<size_t>(std::max(0.0f, text_reveal_chars));
    size_t seen = 0;
    size_t i = 0;
    while (i < text.size()) {
        if ((static_cast<unsigned char>(text[i]) & 0xC0u) != 0x80u) {
            if (seen >= target) break;
            ++seen;
        }
        ++i;
    }
    return text.substr(0, i);
}

void Session::handle_lifecycle(LifecycleEvent event, PlatformHost* host) {
    switch (event) {
        case LifecycleEvent::Suspend:
            suspended = true;
            auto_mode = false;
            skip_mode = false;
            if (host) host->log_info("Session suspended (Rest Mode / Sleep)");
            break;
        case LifecycleEvent::Resume:
            suspended = false;
            if (host) host->log_info("Session resumed");
            break;
        case LifecycleEvent::ControllerDisconnect:
            paused = true;
            auto_mode = false;
            skip_mode = false;
            if (host) host->log_info("Controller disconnected -> auto-paused");
            break;
        case LifecycleEvent::UserSignedOut:
            paused = true;
            auto_mode = false;
            skip_mode = false;
            finished = true;
            if (host) host->log_info("User signed out -> returning to title");
            break;
    }
}

std::string Session::serialize_save_json() const {
    JsonValue::Object root;
    root["version"] = 1;
    root["locale"] = locale;
    root["script_name"] = script_name;
    root["ip"] = static_cast<int64_t>(ip);
    if (background) root["background"] = *background;
    if (bgm) root["bgm"] = *bgm;
    if (speaker) root["speaker"] = *speaker;
    root["text"] = text;
    root["printer_visible"] = printer_visible;

    JsonValue::Object vars_obj;
    for (const auto& [k, v] : variables) {
        if (v.kind == VarValue::Kind::Bool) vars_obj[k] = v.bool_val;
        else if (v.kind == VarValue::Kind::Number) vars_obj[k] = v.num_val;
        else vars_obj[k] = v.str_val;
    }
    root["variables"] = std::move(vars_obj);

    JsonValue::Array unlocked_arr;
    for (const auto& u : unlocked) unlocked_arr.emplace_back(u);
    root["unlocked"] = std::move(unlocked_arr);

    return dump_json(JsonValue(std::move(root)));
}

bool Session::deserialize_save_json(const std::string& json_text, std::string& error) {
    JsonValue root;
    if (!parse_json(json_text, root, error) || !root.is_object()) {
        if (error.empty()) error = "invalid save json object";
        return false;
    }
    if (const auto* v = root.get("locale")) locale = v->as_string();
    if (const auto* v = root.get("script_name")) script_name = to_lower(v->as_string());
    if (const auto* v = root.get("ip")) ip = static_cast<size_t>(v->as_int(0));
    if (const auto* v = root.get("background"); v && v->is_string()) background = v->as_string();
    else background.reset();
    if (const auto* v = root.get("bgm"); v && v->is_string()) bgm = v->as_string();
    else bgm.reset();
    if (const auto* v = root.get("speaker"); v && v->is_string()) speaker = v->as_string();
    else speaker.reset();
    if (const auto* v = root.get("text")) text = v->as_string();
    if (const auto* v = root.get("printer_visible")) printer_visible = v->as_bool(true);

    variables.clear();
    if (const auto* vars = root.get("variables"); vars && vars->is_object()) {
        for (const auto& [k, val] : vars->as_object()) {
            if (val.is_bool()) variables[k] = VarValue::from_bool(val.as_bool());
            else if (val.is_number()) variables[k] = VarValue::from_number(val.as_number());
            else if (val.is_string()) variables[k] = VarValue::from_string(val.as_string());
        }
    }

    unlocked.clear();
    if (const auto* ul = root.get("unlocked"); ul && ul->is_array()) {
        for (const auto& item : ul->as_array()) {
            if (item.is_string()) unlocked.insert(item.as_string());
        }
    }
    choices.clear();
    if_stack.clear();
    finished = false;
    paused = false;
    suspended = false;
    return true;
}

} // namespace mn_adv
