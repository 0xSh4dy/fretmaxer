#pragma once

#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
class HomeView : public juce::Component {
public:
  void paint(juce::Graphics &g) override;
};
} // namespace fretmaxer
