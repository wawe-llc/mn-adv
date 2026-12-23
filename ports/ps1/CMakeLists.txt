cmake_minimum_required(VERSION 3.21)

project(
    mnadv_ps1
    LANGUAGES C ASM
    VERSION 1.0.0
    DESCRIPTION "mn-adv Demo (PS1)"
)

psn00bsdk_add_executable(
    mnadv_ps1
    GPREL
    src/main.c
    src/story.c
    src/cdio.c
    src/audio.c
    src/memcard.c
    src/render.c
)
