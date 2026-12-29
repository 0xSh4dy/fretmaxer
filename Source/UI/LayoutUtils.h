#pragma once

#include "juce_graphics/juce_graphics.h"
#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer::layout {
inline juce::Rectangle<float> getPrimaryScreenBounds() {
  if (const auto *display =
          juce::Desktop::getInstance().getDisplays().getPrimaryDisplay()) {
    return display->userBounds;
  }
  return {0.0f, 0.0f, 1280.0f, 800.0f};
}

inline juce::Rectangle<int> getProportionalScreenSize(float widthRatio,
                                                      float heightRatio) {
  auto screen = getPrimaryScreenBounds().toNearestInt();
  return {screen.proportionOfWidth(widthRatio),
          screen.proportionOfHeight(heightRatio)};
}
} // namespace fretmaxer::layout