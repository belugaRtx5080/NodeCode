#pragma once

struct Color4 {
    float r, g, b, a;
};

namespace Zed {
    constexpr Color4 BG_EDITOR     {0.118f, 0.125f, 0.145f, 1.0f}; // #1E2025
    constexpr Color4 BG_SIDEBAR    {0.094f, 0.102f, 0.122f, 1.0f}; // #181A1F
    constexpr Color4 BG_ACTIVE_ROW {0.157f, 0.173f, 0.204f, 1.0f}; // #282C34
    constexpr Color4 BG_SELECTION  {0.180f, 0.263f, 0.396f, 1.0f}; // #2E4365
    constexpr Color4 BG_MATCH      {0.310f, 0.245f, 0.125f, 1.0f}; // #4F3E20
    constexpr Color4 BG_PANEL      {0.106f, 0.114f, 0.133f, 1.0f}; // #1B1D22
    constexpr Color4 BORDER        {0.200f, 0.220f, 0.259f, 1.0f}; // #333842

    constexpr Color4 TEXT_MAIN     {0.863f, 0.878f, 0.898f, 1.0f}; // #DCE0E5
    constexpr Color4 TEXT_DIM      {0.435f, 0.467f, 0.522f, 1.0f}; // #6F7785
    constexpr Color4 BLUE          {0.380f, 0.686f, 0.937f, 1.0f}; // #61AFEF
    constexpr Color4 GREEN         {0.596f, 0.765f, 0.475f, 1.0f}; // #98C379
    constexpr Color4 AMBER         {0.898f, 0.753f, 0.482f, 1.0f}; // #E5C07B
    constexpr Color4 VIOLET        {0.776f, 0.471f, 0.867f, 1.0f}; // #C678DD
    constexpr Color4 RED           {0.878f, 0.424f, 0.459f, 1.0f}; // #E06C75
    constexpr Color4 CYAN          {0.337f, 0.714f, 0.761f, 1.0f}; // #56B6C2
}
