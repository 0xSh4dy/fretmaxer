#pragma once

#include "juce_graphics/juce_graphics.h"

namespace fretmaxer::theme {
// Core surfaces
inline const juce::Colour ink{0xff080c11};
inline const juce::Colour background{0xff0c1219};
inline const juce::Colour surface{0xff131c26};
inline const juce::Colour surfaceHigh{0xff1a2531};
inline const juce::Colour surfaceLow{0xff0a1017};

// Lines and borders
inline const juce::Colour border{0xff253443};
inline const juce::Colour borderSoft{0xff1b2733};

// Type
inline const juce::Colour text{0xfff3eee4};
inline const juce::Colour textMuted{0xff92a0b0};
inline const juce::Colour textDim{0xff607080};

// Accents
inline const juce::Colour amber{0xfff0a23a};
inline const juce::Colour amberBright{0xfff7bd67};
inline const juce::Colour amberDeep{0xffd67a25};
inline const juce::Colour teal{0xff52c9b9};
inline const juce::Colour rose{0xffe07f63};

inline juce::Font uiFont(float height, bool bold = false) {
  return juce::Font(juce::FontOptions(height, bold ? juce::Font::bold
                                                   : juce::Font::plain));
}
} // namespace fretmaxer::theme
