#include "mn_adv/audio_mixer.hpp"

#include <algorithm>
#include <cmath>

namespace mn_adv {

namespace {

float clamp01(float v) {
    return std::clamp(v, 0.0f, 1.0f);
}

int16_t float_to_i16(float sample) {
    // Soft-clipping limiter to prevent harsh distortion when SFX stacks over BGM.
    const float limited = std::tanh(sample);
    const float scaled = std::clamp(limited * 32767.0f, -32768.0f, 32767.0f);
    return static_cast<int16_t>(scaled);
}

} // namespace

void AudioMixer::set_master_volume(float v) { master_vol_ = clamp01(v); }
void AudioMixer::set_bgm_volume(float v) { bgm_vol_ = clamp01(v); }
void AudioMixer::set_sfx_volume(float v) { sfx_vol_ = clamp01(v); }

void AudioMixer::play_bgm(std::vector<float> stereo_pcm, bool loop, float fade_seconds) {
    bgm_.pcm = std::move(stereo_pcm);
    bgm_.cursor = 0;
    bgm_.loop = loop;
    bgm_.active = !bgm_.pcm.empty();
    bgm_.env_target = 1.0f;
    if (fade_seconds > 0.001f) {
        bgm_.env = 0.0f;
        bgm_.env_step = 1.0f / (fade_seconds * static_cast<float>(kSampleRate));
    } else {
        bgm_.env = 1.0f;
        bgm_.env_step = 0.0f;
    }
}

void AudioMixer::stop_bgm(float fade_seconds) {
    if (!bgm_.active) return;
    bgm_.env_target = 0.0f;
    if (fade_seconds > 0.001f) {
        bgm_.env_step = -bgm_.env / (fade_seconds * static_cast<float>(kSampleRate));
    } else {
        bgm_.env = 0.0f;
        bgm_.env_step = 0.0f;
        bgm_.active = false;
    }
}

void AudioMixer::play_sfx(std::vector<float> stereo_pcm, float gain, float delay_seconds) {
    if (stereo_pcm.empty()) return;
    SfxVoice v;
    v.pcm = std::move(stereo_pcm);
    v.cursor = 0;
    v.delay_frames = delay_seconds > 0.0f
        ? static_cast<size_t>(delay_seconds * static_cast<float>(kSampleRate))
        : 0;
    v.gain = clamp01(gain);
    sfx_voices_.push_back(std::move(v));
}

void AudioMixer::mix_i16(int16_t* dst_interleaved_i16, size_t frame_count) {
    const float bgm_gain = master_vol_ * bgm_vol_;
    const float sfx_gain = master_vol_ * sfx_vol_;

    for (size_t f = 0; f < frame_count; ++f) {
        float left = 0.0f;
        float right = 0.0f;

        if (bgm_.active && bgm_.pcm.size() >= 2) {
            const size_t total_frames = bgm_.pcm.size() / 2;
            if (bgm_.cursor >= total_frames) {
                if (bgm_.loop) bgm_.cursor = 0;
                else bgm_.active = false;
            }
            if (bgm_.active) {
                if (bgm_.env_step != 0.0f) {
                    bgm_.env += bgm_.env_step;
                    if ((bgm_.env_step > 0.0f && bgm_.env >= bgm_.env_target) ||
                        (bgm_.env_step < 0.0f && bgm_.env <= bgm_.env_target)) {
                        bgm_.env = bgm_.env_target;
                        bgm_.env_step = 0.0f;
                        if (bgm_.env <= 0.0f) bgm_.active = false;
                    }
                }
                const float g = bgm_.env * bgm_gain;
                left += bgm_.pcm[bgm_.cursor * 2] * g;
                right += bgm_.pcm[bgm_.cursor * 2 + 1] * g;
                ++bgm_.cursor;
            }
        }

        for (auto& voice : sfx_voices_) {
            if (voice.delay_frames > 0) {
                --voice.delay_frames;
                continue;
            }
            const size_t total_frames = voice.pcm.size() / 2;
            if (voice.cursor < total_frames) {
                const float g = voice.gain * sfx_gain;
                left += voice.pcm[voice.cursor * 2] * g;
                right += voice.pcm[voice.cursor * 2 + 1] * g;
                ++voice.cursor;
            }
        }

        dst_interleaved_i16[f * 2] = float_to_i16(left);
        dst_interleaved_i16[f * 2 + 1] = float_to_i16(right);
    }

    sfx_voices_.erase(
        std::remove_if(sfx_voices_.begin(), sfx_voices_.end(), [](const SfxVoice& v) {
            return v.delay_frames == 0 && v.cursor >= v.pcm.size() / 2;
        }),
        sfx_voices_.end());
}

} // namespace mn_adv
