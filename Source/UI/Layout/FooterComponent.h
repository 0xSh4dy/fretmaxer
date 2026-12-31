#pragma once

#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
class FooterComponent : public juce::Component {
public:
  FooterComponent();
  void resized() override;
  void paint(juce::Graphics &g) override;

private:
  juce::Label label_;
  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(FooterComponent)
};
} // namespace fretmaxer
