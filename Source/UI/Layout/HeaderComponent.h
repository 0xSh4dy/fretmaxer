#pragma once

#include "UI/Layout/ViewMode.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include <functional>

namespace fretmaxer {
class HeaderComponent : public juce::Component {
  using ButtonClickCallback = std::function<void(ViewMode)>;

public:
  HeaderComponent();
  void resized() override;
  void paint(juce::Graphics &g) override;
  void setButtonClickCallback(ButtonClickCallback callback) {
    onButtonClicked_ = callback;
  }

private:
  void configureButton(juce::Button &b, ViewMode mode);
  ViewMode currentMode_ = ViewMode::Home;
  juce::TextButton homeButton_{"HOME"};
  juce::TextButton plotButton_{"BEND / VIB"};
  juce::TextButton tunerButton_{"TUNER"};

  juce::Rectangle<int> brandBounds_;
  juce::Rectangle<int> navTrackBounds_;
  juce::Rectangle<int> statusChipBounds_;
  ButtonClickCallback onButtonClicked_;

  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(HeaderComponent)
};
} // namespace fretmaxer
