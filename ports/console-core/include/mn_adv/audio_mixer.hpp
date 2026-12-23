#pragma once

#include <cstddef>
#include <cstdint>
#include <vector>

namespace mn_adv {

// Pure C++20 48kHz stereo PCM mixer shared across native and console backends.
class AudioMixer {
public:
    static constexpr uint32_t kSampleRate = 48000;
    static constexpr uint32_t kChannels = 2;

    void set_master_volume(float v);
    void set_bgm_volume(float v);
    void set_sfx_volume(float v);

    // PCM buffers are interleaved 48kHz stereo float [-1, 1].
    void play_bgm(std::vector<float> stereo_pcm, bool loop, float fade_seconds);
    void stop_bgm(float fade_seconds);
    void play_sfx(std::vector<float> stereo_pcm, float gain, float delay_seconds);

    // Mixes `frame_count` stereo frames into `dst_interleaved_i16` (length = frame_count * 2).
    void mix_i16(int16_t* dst_interleaved_i16, size_t frame_count);

    bool bgm_active() const { return !bgm_.pcm.empty() && bgm_.active; }
    size_t active_sfx_count() const { return sfx_voices_.size(); }

private:
    struct BgmTrack {
        std::vector<float> pcm;
        size_t cursor = 0; // frame index
        bool loop = true;
        bool active = false;
        float env = 0.0f;
        float env_target = 0.0f;
        float env_step = 0.0f;
    };

    struct SfxVoice {
        std::vector<float> pcm;
        size_t cursor = 0;
        size_t delay_frames = 0;
        float gain = 1.0f;
    };

    float master_vol_ = 1.0f;
    float bgm_vol_ = 0.8f;
    float sfx_vol_ = 0.9f;
    BgmTrack bgm_;
    std::vector<SfxVoice> sfx_voices_;
};

} // namespace mn_adv
