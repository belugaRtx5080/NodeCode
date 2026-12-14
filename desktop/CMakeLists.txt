cmake_minimum_required(VERSION 3.20)
project(nodecode-desktop LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(SDL3 REQUIRED)
find_package(OpenGL REQUIRED)
find_package(Freetype REQUIRED)
find_package(Fontconfig REQUIRED)

add_executable(nodecode-desktop
    src/main.cpp
    src/renderer.cpp
)

target_include_directories(nodecode-desktop PRIVATE
    ${CMAKE_SOURCE_DIR}/../crates/nodecode-core/include
    ${FREETYPE_INCLUDE_DIRS}
)

target_link_libraries(nodecode-desktop PRIVATE
    SDL3::SDL3
    OpenGL::GL
    Freetype::Freetype
    Fontconfig::Fontconfig
    ${CMAKE_SOURCE_DIR}/../target/release/libnodecode_core.so
)

set_target_properties(nodecode-desktop PROPERTIES
    BUILD_RPATH "${CMAKE_SOURCE_DIR}/../target/release"
)
