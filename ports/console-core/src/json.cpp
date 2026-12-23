#include "mn_adv/json.hpp"

#include <cctype>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <sstream>

namespace mn_adv {

namespace {

void append_utf8(std::string& out, uint32_t cp) {
    if (cp <= 0x7F) {
        out.push_back(static_cast<char>(cp));
    } else if (cp <= 0x7FF) {
        out.push_back(static_cast<char>(0xC0 | ((cp >> 6) & 0x1F)));
        out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
    } else if (cp <= 0xFFFF) {
        out.push_back(static_cast<char>(0xE0 | ((cp >> 12) & 0x0F)));
        out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3F)));
        out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
    } else if (cp <= 0x10FFFF) {
        out.push_back(static_cast<char>(0xF0 | ((cp >> 18) & 0x07)));
        out.push_back(static_cast<char>(0x80 | ((cp >> 12) & 0x3F)));
        out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3F)));
        out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
    }
}

struct Parser {
    const std::string& src;
    size_t pos = 0;
    std::string error;

    void skip_ws() {
        while (pos < src.size() &&
               (src[pos] == ' ' || src[pos] == '\t' || src[pos] == '\r' || src[pos] == '\n')) {
            ++pos;
        }
    }

    bool parse_value(JsonValue& out) {
        skip_ws();
        if (pos >= src.size()) {
            error = "unexpected end of json";
            return false;
        }
        char c = src[pos];
        if (c == '{') return parse_object(out);
        if (c == '[') return parse_array(out);
        if (c == '"') {
            std::string s;
            if (!parse_string(s)) return false;
            out = JsonValue(std::move(s));
            return true;
        }
        if (c == 't' && src.compare(pos, 4, "true") == 0) {
            pos += 4;
            out = JsonValue(true);
            return true;
        }
        if (c == 'f' && src.compare(pos, 5, "false") == 0) {
            pos += 5;
            out = JsonValue(false);
            return true;
        }
        if (c == 'n' && src.compare(pos, 4, "null") == 0) {
            pos += 4;
            out = JsonValue(nullptr);
            return true;
        }
        if (c == '-' || std::isdigit(static_cast<unsigned char>(c))) {
            return parse_number(out);
        }
        error = std::string("unexpected character at byte ") + std::to_string(pos);
        return false;
    }

    bool parse_hex4(uint32_t& out) {
        if (pos + 4 > src.size()) {
            error = "truncated unicode escape";
            return false;
        }
        uint32_t v = 0;
        for (int i = 0; i < 4; ++i) {
            char c = src[pos++];
            v <<= 4;
            if (c >= '0' && c <= '9') v |= static_cast<uint32_t>(c - '0');
            else if (c >= 'a' && c <= 'f') v |= static_cast<uint32_t>(10 + c - 'a');
            else if (c >= 'A' && c <= 'F') v |= static_cast<uint32_t>(10 + c - 'A');
            else {
                error = "invalid hex digit in unicode escape";
                return false;
            }
        }
        out = v;
        return true;
    }

    bool parse_string(std::string& out) {
        if (pos >= src.size() || src[pos] != '"') {
            error = "expected '\"'";
            return false;
        }
        ++pos;
        out.clear();
        while (pos < src.size()) {
            char c = src[pos++];
            if (c == '"') return true;
            if (c == '\\') {
                if (pos >= src.size()) {
                    error = "unterminated escape sequence";
                    return false;
                }
                char esc = src[pos++];
                switch (esc) {
                    case '"': out.push_back('"'); break;
                    case '\\': out.push_back('\\'); break;
                    case '/': out.push_back('/'); break;
                    case 'b': out.push_back('\b'); break;
                    case 'f': out.push_back('\f'); break;
                    case 'n': out.push_back('\n'); break;
                    case 'r': out.push_back('\r'); break;
                    case 't': out.push_back('\t'); break;
                    case 'u': {
                        uint32_t cp = 0;
                        if (!parse_hex4(cp)) return false;
                        if (cp >= 0xD800 && cp <= 0xDBFF) {
                            if (pos + 2 <= src.size() && src[pos] == '\\' && src[pos + 1] == 'u') {
                                pos += 2;
                                uint32_t low = 0;
                                if (!parse_hex4(low)) return false;
                                if (low >= 0xDC00 && low <= 0xDFFF) {
                                    cp = 0x10000 + (((cp - 0xD800) << 10) | (low - 0xDC00));
                                }
                            }
                        }
                        append_utf8(out, cp);
                        break;
                    }
                    default:
                        error = "invalid escape character";
                        return false;
                }
            } else {
                out.push_back(c);
            }
        }
        error = "unterminated string";
        return false;
    }

    bool parse_number(JsonValue& out) {
        const char* start = src.c_str() + pos;
        char* end = nullptr;
        double v = std::strtod(start, &end);
        if (end == start) {
            error = "invalid number";
            return false;
        }
        pos = static_cast<size_t>(end - src.c_str());
        out = JsonValue(v);
        return true;
    }

    bool parse_array(JsonValue& out) {
        ++pos; // '['
        JsonValue::Array arr;
        skip_ws();
        if (pos < src.size() && src[pos] == ']') {
            ++pos;
            out = JsonValue(std::move(arr));
            return true;
        }
        while (true) {
            JsonValue elem;
            if (!parse_value(elem)) return false;
            arr.push_back(std::move(elem));
            skip_ws();
            if (pos >= src.size()) {
                error = "unterminated array";
                return false;
            }
            if (src[pos] == ']') {
                ++pos;
                out = JsonValue(std::move(arr));
                return true;
            }
            if (src[pos] != ',') {
                error = "expected ',' or ']' in array";
                return false;
            }
            ++pos;
        }
    }

    bool parse_object(JsonValue& out) {
        ++pos; // '{'
        JsonValue::Object obj;
        skip_ws();
        if (pos < src.size() && src[pos] == '}') {
            ++pos;
            out = JsonValue(std::move(obj));
            return true;
        }
        while (true) {
            skip_ws();
            std::string key;
            if (!parse_string(key)) return false;
            skip_ws();
            if (pos >= src.size() || src[pos] != ':') {
                error = "expected ':' in object";
                return false;
            }
            ++pos;
            JsonValue val;
            if (!parse_value(val)) return false;
            obj.emplace(std::move(key), std::move(val));
            skip_ws();
            if (pos >= src.size()) {
                error = "unterminated object";
                return false;
            }
            if (src[pos] == '}') {
                ++pos;
                out = JsonValue(std::move(obj));
                return true;
            }
            if (src[pos] != ',') {
                error = "expected ',' or '}' in object";
                return false;
            }
            ++pos;
        }
    }
};

void write_escaped_string(std::string& out, const std::string& s) {
    out.push_back('"');
    for (unsigned char c : s) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (c < 0x20) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned int>(c));
                    out += buf;
                } else {
                    out.push_back(static_cast<char>(c));
                }
                break;
        }
    }
    out.push_back('"');
}

void dump_value(std::string& out, const JsonValue& v) {
    if (v.is_null()) {
        out += "null";
    } else if (v.is_bool()) {
        out += v.as_bool() ? "true" : "false";
    } else if (v.is_number()) {
        double d = v.as_number();
        if (std::isfinite(d) && std::floor(d) == d && std::abs(d) < 9007199254740992.0) {
            out += std::to_string(static_cast<int64_t>(d));
        } else {
            std::ostringstream oss;
            oss << d;
            out += oss.str();
        }
    } else if (v.is_string()) {
        write_escaped_string(out, v.as_string());
    } else if (v.is_array()) {
        out.push_back('[');
        const auto& arr = v.as_array();
        for (size_t i = 0; i < arr.size(); ++i) {
            if (i > 0) out.push_back(',');
            dump_value(out, arr[i]);
        }
        out.push_back(']');
    } else if (v.is_object()) {
        out.push_back('{');
        const auto& obj = v.as_object();
        bool first = true;
        for (const auto& [k, val] : obj) {
            if (!first) out.push_back(',');
            first = false;
            write_escaped_string(out, k);
            out.push_back(':');
            dump_value(out, val);
        }
        out.push_back('}');
    }
}

} // namespace

bool parse_json(const std::string& input, JsonValue& out, std::string& error) {
    Parser parser{input, 0, {}};
    if (!parser.parse_value(out)) {
        error = parser.error;
        return false;
    }
    parser.skip_ws();
    if (parser.pos != input.size()) {
        error = "trailing characters after json";
        return false;
    }
    return true;
}

std::string dump_json(const JsonValue& value) {
    std::string out;
    dump_value(out, value);
    return out;
}

} // namespace mn_adv
