cmake_minimum_required(VERSION 3.20)
project(mn_adv_console_core LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(mn_adv_console_core STATIC
    src/json.cpp
    src/engine.cpp
    src/renderer.cpp
    src/screens.cpp
    src/audio_mixer.cpp
)

target_include_directories(mn_adv_console_core PUBLIC
    ${CMAKE_CURRENT_SOURCE_DIR}/include
)

if(MSVC)
    target_compile_options(mn_adv_console_core PRIVATE /W4 /utf-8)
else()
    # Enable strong stack protection on Clang/GCC toolchains.
    target_compile_options(mn_adv_console_core PRIVATE -Wall -Wextra -fstack-protector-strong)
endif()

option(MN_ADV_BUILD_TESTS "Build host verification tests" ON)
if(MN_ADV_BUILD_TESTS)
    add_executable(mn_adv_console_tests
        tests/main_test.cpp
    )
    target_link_libraries(mn_adv_console_tests PRIVATE mn_adv_console_core)
    if(MSVC)
        target_compile_options(mn_adv_console_tests PRIVATE /W4 /utf-8)
    endif()
endif()
